use crate::protocol::dlp::{Database, Item};
use std::io::{self, ErrorKind, Write};

fn malformed() -> io::Error {
    io::Error::new(
        ErrorKind::InvalidData,
        "invalid Palm database or file offset",
    )
}

// DLP dates are local calendar fields. Palm file timestamps count from 1904.
fn timestamp(bytes: [u8; 8]) -> io::Result<u32> {
    if bytes == [0; 8] {
        return Ok(0);
    }
    let [hi, lo, month, day, hour, minute, second, _] = bytes;
    let year = u16::from_be_bytes([hi, lo]);
    if !(1904..=2040).contains(&year)
        || !(1..=12).contains(&month)
        || hour >= 24
        || minute >= 60
        || second >= 60
    {
        return Err(malformed());
    }
    let months = [
        31,
        if year % 4 == 0 { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let index = usize::from(month - 1);
    if day == 0 || day > months[index] {
        return Err(malformed());
    }
    let years = u64::from(year - 1904);
    let days = years * 365
        + years.div_ceil(4)
        + months[..index].iter().copied().map(u64::from).sum::<u64>()
        + u64::from(day - 1);
    (days * 86400 + u64::from(hour) * 3600 + u64::from(minute) * 60 + u64::from(second))
        .try_into()
        .map_err(|_| malformed())
}

fn advance(offset: &mut u32, len: usize) -> io::Result<[u8; 4]> {
    let start = offset.to_be_bytes();
    *offset = offset
        .checked_add(len.try_into().map_err(|_| malformed())?)
        .ok_or_else(malformed)?;
    Ok(start)
}

/// Write a classic, single-list PDB or PRC to a new stream.
pub fn write_database(mut out: impl Write, db: &Database) -> io::Result<()> {
    let h = &db.header;
    let name = &h.info.name;
    if name.is_empty() || name.len() > 31 || name.contains(&0) {
        return Err(malformed());
    }
    let resources = h.flags & 1 != 0;
    let count = u16::try_from(db.items.len()).map_err(|_| malformed())?;
    // 78-byte header plus index and two-byte gap.
    let mut offset = 80 + u32::from(count) * if resources { 10 } else { 8 };
    let mut head = [0u8; 78];
    head[..name.len()].copy_from_slice(name);
    head[32..34].copy_from_slice(&(h.flags & !0x8002).to_be_bytes());
    head[34..36].copy_from_slice(&h.version.to_be_bytes());
    for (dst, date) in head[36..48].chunks_exact_mut(4).zip(h.dates) {
        dst.copy_from_slice(&timestamp(date)?.to_be_bytes());
    }
    head[48..52].copy_from_slice(&h.modification.to_be_bytes());
    for (pos, block) in [(52, &db.app), (56, &db.sort)] {
        if !block.is_empty() {
            head[pos..pos + 4].copy_from_slice(&advance(&mut offset, block.len())?)
        }
    }
    head[60..64].copy_from_slice(&h.info.database_type);
    head[64..68].copy_from_slice(&h.info.creator);
    head[76..].copy_from_slice(&count.to_be_bytes());
    out.write_all(&head)?;
    for item in &db.items {
        match item {
            Item::Record {
                uid,
                attributes,
                category,
                data,
            } if !resources && *uid <= 0xffffff && *category < 16 => {
                out.write_all(&advance(&mut offset, data.len())?)?;
                out.write_all(&[(attributes & 0xf0) | category])?;
                out.write_all(&uid.to_be_bytes()[1..])?;
            }
            Item::Resource { kind, id, data } if resources => {
                out.write_all(kind)?;
                out.write_all(&id.to_be_bytes())?;
                out.write_all(&advance(&mut offset, data.len())?)?;
            }
            _ => return Err(malformed()),
        }
    }
    out.write_all(&[0, 0])?;
    out.write_all(&db.app)?;
    out.write_all(&db.sort)?;
    for item in &db.items {
        let (Item::Record { data, .. } | Item::Resource { data, .. }) = item;
        out.write_all(data)?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::dlp::{DatabaseInfo, Header};

    #[test]
    fn writes_both_indexes_and_optional_blocks() {
        let mut db = Database {
            header: Header {
                info: DatabaseInfo {
                    name: b"Example".to_vec(),
                    database_type: *b"DATA",
                    creator: *b"M4aa",
                },
                flags: 0x8002,
                version: 3,
                modification: 7,
                dates: [[0; 8]; 3],
            },
            app: vec![],
            sort: vec![],
            items: vec![],
        };
        let encode = |db: &Database| {
            let mut out = vec![];
            write_database(&mut out, db).unwrap();
            out
        };
        assert_eq!(encode(&db).len(), 80);
        db.app = vec![5, 6];
        db.sort = vec![7];
        db.items.push(Item::Record {
            uid: 0x123456,
            attributes: 0x10,
            category: 3,
            data: vec![8],
        });
        let out = encode(&db);
        assert_eq!(&out[32..36], &[0, 0, 0, 3]);
        assert_eq!(&out[52..60], &[0, 0, 0, 88, 0, 0, 0, 90]);
        assert_eq!(
            &out[76..],
            &[0, 1, 0, 0, 0, 91, 0x13, 0x12, 0x34, 0x56, 0, 0, 5, 6, 7, 8]
        );
        db.header.flags = 1;
        assert!(write_database(io::sink(), &db).is_err());
        db.items[0] = Item::Resource {
            kind: *b"TEST",
            id: 12,
            data: vec![],
        };
        assert_eq!(&encode(&db)[78..], b"TEST\0\x0c\0\0\0]\0\0\x05\x06\x07");
        assert!(advance(&mut u32::MAX.clone(), 1).is_err());
        assert_eq!(
            timestamp([7, 229, 3, 31, 1, 46, 40, 0]).unwrap(),
            3700000000
        );
    }
}
