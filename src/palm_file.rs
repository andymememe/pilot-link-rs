use crate::protocol::dlp::{Database, DatabaseInfo, Header, Item};
use std::collections::HashSet;
use std::io::{self, ErrorKind, Write};

fn malformed() -> io::Error {
    io::Error::new(
        ErrorKind::InvalidData,
        "invalid Palm database or file offset",
    )
}

// The only century in the Palm epoch (1904–2040) is a leap year.
fn month_lengths(year: u16) -> [u8; 12] {
    [
        31,
        if year.is_multiple_of(4) { 29 } else { 28 },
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
    ]
}

// DLP dates are local calendar fields. Palm file timestamps count from 1904.
fn timestamp(bytes: [u8; 8]) -> io::Result<u32> {
    // Palm OS leaves the remaining fields unspecified for a missing date.
    if bytes[..2] == [0, 0] {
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
    let months = month_lengths(year);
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

pub const MAX_FILE_SIZE: usize = 80 + 10 * u16::MAX as usize + 64 * 1024 * 1024;

fn calendar(seconds: u32) -> [u8; 8] {
    if seconds == 0 {
        return [0; 8];
    }
    let mut days = seconds / 86400;
    let mut year = 1904u16;
    loop {
        let length = if year.is_multiple_of(4) { 366 } else { 365 };
        if days < length {
            break;
        }
        days -= length;
        year += 1;
    }
    let mut month = 1;
    for length in month_lengths(year).map(u32::from) {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    let [hi, lo] = year.to_be_bytes();
    [
        hi,
        lo,
        month,
        days as u8 + 1,
        (seconds / 3600 % 24) as u8,
        (seconds / 60 % 60) as u8,
        (seconds % 60) as u8,
        0,
    ]
}

/// Decode the classic single-list layout emitted by write_database.
/// Validate the whole index before copying any payload.
pub fn read_database(bytes: &[u8]) -> io::Result<Database> {
    if !(80..=MAX_FILE_SIZE).contains(&bytes.len()) {
        return Err(malformed());
    }
    let word = |i: usize| u16::from_be_bytes(bytes[i..i + 2].try_into().unwrap());
    let long = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
    let end = bytes[..32]
        .iter()
        .position(|&b| b == 0)
        .ok_or_else(malformed)?;
    let flags = word(32);
    let resources = flags & 1 != 0;
    let width = if resources { 10 } else { 8 };
    let count = usize::from(word(76));
    let start = 80 + count * width;
    if end == 0
        || bytes[end..32].iter().any(|&b| b != 0)
        || long(72) != 0
        || start > bytes.len()
        || word(start - 2) != 0
        || bytes.len() - start > 64 * 1024 * 1024
    {
        return Err(malformed());
    }
    let mut offsets = Vec::with_capacity(count + 3);
    for offset in [long(52), long(56)] {
        if offset != 0 {
            offsets.push(offset as usize);
        }
    }
    let mut ids = HashSet::new();
    for i in (78..start - 2).step_by(width) {
        let key = if resources {
            offsets.push(long(i + 6) as usize);
            (long(i), word(i + 4))
        } else {
            offsets.push(long(i) as usize);
            let uid = long(i + 4) & 0xffffff;
            if uid == 0 {
                return Err(malformed());
            }
            (uid, 0)
        };
        if !ids.insert(key) {
            return Err(malformed());
        }
    }
    offsets.push(bytes.len());
    if offsets[0] != start
        || offsets
            .windows(2)
            .any(|w| w[1] < w[0] || w[1] - w[0] > u16::MAX as usize)
    {
        return Err(malformed());
    }
    let mut parts = offsets.windows(2).map(|w| bytes[w[0]..w[1]].to_vec());
    let mut block = |i| {
        if long(i) == 0 {
            return Ok(Vec::new());
        }
        parts.next().filter(|b| !b.is_empty()).ok_or_else(malformed)
    };
    let app = block(52)?;
    let sort = block(56)?;
    let items = (78..start - 2)
        .step_by(width)
        .zip(parts)
        .map(|(i, data)| {
            if resources {
                Item::Resource {
                    kind: bytes[i..i + 4].try_into().unwrap(),
                    id: word(i + 4),
                    data,
                }
            } else {
                Item::Record {
                    uid: long(i + 4) & 0xffffff,
                    attributes: bytes[i + 4] & 0xf0,
                    category: bytes[i + 4] & 15,
                    data,
                }
            }
        })
        .collect();
    Ok(Database {
        header: Header {
            info: DatabaseInfo {
                name: bytes[..end].to_vec(),
                database_type: bytes[60..64].try_into().unwrap(),
                creator: bytes[64..68].try_into().unwrap(),
            },
            flags,
            version: word(34),
            modification: long(48),
            dates: [36, 40, 44].map(|i| calendar(long(i))),
        },
        app,
        sort,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::dlp::{DatabaseInfo, Header};

    #[test]
    fn zero_year_means_no_date_even_with_residual_fields() {
        assert_eq!(timestamp([0; 8]).unwrap(), 0);
        assert_eq!(timestamp([0, 0, 0, 0, 0, 0, 5, 0x43]).unwrap(), 0);
        assert!(timestamp([7, 234, 0, 0, 0, 0, 5, 0x43]).is_err());
    }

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
            let mut again = vec![];
            write_database(&mut again, &read_database(&out).unwrap()).unwrap();
            assert_eq!(out, again);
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

    #[test]
    fn rejects_bad_indexes_and_oversized_items() {
        for t in [0, 1, 86400 * 60, 3700000000, u32::MAX] {
            assert_eq!(timestamp(calendar(t)).unwrap(), t);
        }
        for resource in [false, true] {
            let width = if resource { 10 } else { 8 };
            let start = 80 + 2 * width;
            let mut file = vec![0; start + 2];
            file[0] = b'A';
            file[33] = resource as u8;
            file[77] = 2;
            let pos = if resource { 84 } else { 78 };
            for n in 0..2 {
                let i = pos + n * width;
                file[i + 3] = (start + n) as u8;
                file[if resource { i - 1 } else { i + 7 }] = 1;
            }
            assert!(read_database(&file).is_err());
            file[if resource { pos - 1 } else { pos + 7 }] = 2;
            assert_eq!(read_database(&file).unwrap().items.len(), 2);
            for n in 0..start + 1 {
                assert!(read_database(&file[..n]).is_err());
            }
            for offset in [0, 1, 255] {
                let mut bad = file.clone();
                bad[pos + width + 3] = offset;
                assert!(read_database(&bad).is_err());
            }
            file.resize(start + 1 + 65535, 0);
            assert!(read_database(&file).is_ok());
            file.push(0);
            assert!(read_database(&file).is_err());
        }
    }
}
