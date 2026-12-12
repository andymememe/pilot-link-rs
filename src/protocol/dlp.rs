//! DLP: Desktop Link Protocol
//!
//! The Desktop Link Protocol (DLP) provides remote access to Palm OS data storage and other subsystems.
//! DLP facilitates efficient data synchronization between desktop (PC, Macintosh, etc.) and Palm OS applications, database backup, installation of code patches, extensions, applications, and other databases, as well as Remote Interapplication Communication (RIAC) and Remote Procedure Calls (RPC).

use std::{fmt, io, time::Duration};

use super::{
    padp::Exchange,
    serial::{SerialSession, deadline_after},
};

const READ_SYS_INFO: u8 = 0x12;
const READ_DB_LIST: u8 = 0x16;
const OPEN_CONDUIT: u8 = 0x2e;
const END_OF_SYNC: u8 = 0x2f;
const NOT_FOUND: u16 = 5;
const SYNC_ERROR: u16 = 0x12;
const RAM_DATABASES: u8 = 0x80;
const BATCH: u8 = 0x20;

#[derive(Debug, PartialEq, Eq)]
pub struct SystemInfo {
    pub rom_version: u32,
    pub dlp_version: Option<(u16, u16)>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DatabaseInfo {
    /// Name bytes as returned by Palm OS, before the terminating NUL.
    pub name: Vec<u8>,
    pub database_type: [u8; 4],
    pub creator: [u8; 4],
}

#[derive(Debug)]
pub struct Inventory {
    pub system: SystemInfo,
    pub databases: Vec<DatabaseInfo>,
}

#[derive(Debug)]
pub enum Error {
    Transport {
        command: &'static str,
        source: io::Error,
    },
    InvalidResponse {
        command: &'static str,
        reason: &'static str,
    },
    Palm {
        command: &'static str,
        status: u16,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport { command, source } => write!(formatter, "{command}: {source}"),
            Self::InvalidResponse { command, reason } => {
                write!(formatter, "{command}: invalid DLP response: {reason}")
            }
            Self::Palm { command, status } => {
                write!(formatter, "{command}: Palm DLP status 0x{status:04x}")?;
                if *status == SYNC_ERROR {
                    write!(formatter, " (sync error or cancellation)")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Transport { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl SerialSession {
    /// Reads system information and RAM database metadata for card 0, and ends HotSync.
    /// Each command has its own timeout. The port is released on success or failure.
    pub fn list_ram_databases(mut self, timeout: Duration) -> Result<Inventory, Error> {
        let mut exchange = Exchange::default();
        let request = |command, argument: &[u8]| {
            let name = command_name(command);
            let deadline = deadline_after(timeout).map_err(|source| Error::Transport {
                command: name,
                source,
            })?;
            exchange
                .request(&mut self.link, &encode(command, argument), deadline)
                .map_err(|source| Error::Transport {
                    command: name,
                    source,
                })
        };

        collect_inventory(request)
    }
}

fn collect_inventory(
    mut request: impl FnMut(u8, &[u8]) -> Result<Vec<u8>, Error>,
) -> Result<Inventory, Error> {
    let info = request(READ_SYS_INFO, &[0, 1, 0, 4])?;
    let system = system_info(&response(READ_SYS_INFO, &info)?)?;
    expect_no_arguments(OPEN_CONDUIT, &request(OPEN_CONDUIT, &[])?)?;

    let flags = if system.dlp_version >= Some((1, 2)) {
        RAM_DATABASES | BATCH
    } else {
        RAM_DATABASES
    };
    let mut databases = Vec::new();
    let mut start = 0u16;
    let mut more = false;
    loop {
        let [high, low] = start.to_be_bytes();
        let page = request(READ_DB_LIST, &[flags, 0, high, low])?;
        let arguments = match response(READ_DB_LIST, &page) {
            Err(Error::Palm {
                status: NOT_FOUND, ..
            }) if !more => break,
            other => other?,
        };
        let (next, has_more) = database_page(&arguments, start, &mut databases)?;
        match next {
            Some(next) => start = next,
            None if !more && !has_more => break,
            None => {
                return Err(invalid(
                    READ_DB_LIST,
                    "empty page while more databases were reported",
                ));
            }
        }
        more = has_more;
    }

    // Request normal termination only after both reads succeeded. Any error drops the port.
    expect_no_arguments(END_OF_SYNC, &request(END_OF_SYNC, &[0, 0])?)?;
    Ok(Inventory { system, databases })
}

fn encode(command: u8, argument: &[u8]) -> Vec<u8> {
    if argument.is_empty() {
        return vec![command, 0];
    }
    // All commands here have at most one argument of two or four bytes.
    let mut bytes = vec![command, 1, 0x20, argument.len() as u8];
    bytes.extend_from_slice(argument);
    bytes
}

fn response(command: u8, bytes: &[u8]) -> Result<Vec<&[u8]>, Error> {
    let Some((&[reply, count, high, low], mut payload)) = bytes.split_first_chunk::<4>() else {
        return Err(invalid(command, "short DLP header"));
    };
    if reply != (command | 0x80) {
        return Err(invalid(command, "unexpected DLP command"));
    }
    let status = u16::from_be_bytes([high, low]);
    let mut arguments = Vec::new();
    for index in 0..count {
        let (kind, length, data) = argument_header(payload)
            .ok_or_else(|| invalid(command, "short or invalid DLP argument header"))?;
        if kind != index.saturating_add(0x20) {
            return Err(invalid(command, "unexpected DLP argument ID"));
        }
        let (argument, rest) = data
            .split_at_checked(length)
            .ok_or_else(|| invalid(command, "truncated DLP argument"))?;
        arguments.push(argument);
        payload = rest;
    }
    if !payload.is_empty() {
        return Err(invalid(command, "trailing bytes after DLP arguments"));
    }
    if status != 0 {
        return Err(Error::Palm {
            command: command_name(command),
            status,
        });
    }
    Ok(arguments)
}

fn argument_header(bytes: &[u8]) -> Option<(u8, usize, &[u8])> {
    let kind = *bytes.first()?;
    let (length, data) = match kind & 0xc0 {
        0x00 => {
            let (&[_, length], data) = bytes.split_first_chunk::<2>()?;
            (usize::from(length), data)
        }
        0x80 => {
            let (&[_, _, high, low], data) = bytes.split_first_chunk::<4>()?;
            (usize::from(u16::from_be_bytes([high, low])), data)
        }
        0x40 => {
            let (&[_, _, a, b, c, d], data) = bytes.split_first_chunk::<6>()?;
            (
                usize::try_from(u32::from_be_bytes([a, b, c, d])).ok()?,
                data,
            )
        }
        _ => return None,
    };
    Some((kind & 0x3f, length, data))
}

fn system_info(arguments: &[&[u8]]) -> Result<SystemInfo, Error> {
    let (basic, extended) = match arguments {
        [basic] => (*basic, None),
        [basic, extended] => (*basic, Some(*extended)),
        _ => {
            return Err(invalid(
                READ_SYS_INFO,
                "expected basic and optional extended system information",
            ));
        }
    };
    if basic.len() < 10 || basic.len() < 10 + usize::from(basic[9]) {
        return Err(invalid(READ_SYS_INFO, "short system information"));
    }
    let dlp_version = match extended {
        Some(bytes) if bytes.len() >= 12 => Some((u16_at(bytes, 0), u16_at(bytes, 2))),
        Some(_) => return Err(invalid(READ_SYS_INFO, "short extended system information")),
        None => None,
    };
    Ok(SystemInfo {
        rom_version: u32::from_be_bytes(basic[..4].try_into().unwrap()),
        dlp_version,
    })
}

fn database_page(
    arguments: &[&[u8]],
    mut start: u16,
    databases: &mut Vec<DatabaseInfo>,
) -> Result<(Option<u16>, bool), Error> {
    let [argument] = arguments else {
        return Err(invalid(READ_DB_LIST, "expected one database list argument"));
    };
    let Some((&[_, _, more, count], mut entries)) = argument.split_first_chunk::<4>() else {
        return Err(invalid(READ_DB_LIST, "short database list header"));
    };
    for _ in 0..count {
        let size = usize::from(
            *entries
                .first()
                .ok_or_else(|| invalid(READ_DB_LIST, "missing database entry"))?,
        );
        let (entry, rest) = entries
            .split_at_checked(size)
            .filter(|(entry, _)| entry.len() >= 45)
            .ok_or_else(|| invalid(READ_DB_LIST, "truncated database entry"))?;
        let index = u16_at(entry, 42);
        start = index
            .checked_add(1)
            .filter(|_| index >= start)
            .ok_or_else(|| invalid(READ_DB_LIST, "database index did not advance"))?;
        let name = &entry[44..];
        let end = name
            .iter()
            .position(|&byte| byte == 0)
            .ok_or_else(|| invalid(READ_DB_LIST, "unterminated database name"))?;
        databases.push(DatabaseInfo {
            name: name[..end].to_vec(),
            database_type: entry[4..8].try_into().unwrap(),
            creator: entry[8..12].try_into().unwrap(),
        });
        entries = rest;
    }
    if !entries.is_empty() {
        return Err(invalid(
            READ_DB_LIST,
            "trailing bytes after database list entries",
        ));
    }
    Ok(((count != 0).then_some(start), more != 0))
}

fn u16_at(bytes: &[u8], offset: usize) -> u16 {
    u16::from_be_bytes([bytes[offset], bytes[offset + 1]])
}

fn expect_no_arguments(command: u8, bytes: &[u8]) -> Result<(), Error> {
    if !response(command, bytes)?.is_empty() {
        return Err(invalid(command, "unexpected DLP arguments"));
    }
    Ok(())
}

fn command_name(command: u8) -> &'static str {
    match command {
        READ_SYS_INFO => "ReadSysInfo",
        READ_DB_LIST => "ReadDBList",
        OPEN_CONDUIT => "OpenConduit",
        END_OF_SYNC => "EndOfSync",
        _ => unreachable!("unknown command"),
    }
}

fn invalid(command: u8, reason: &'static str) -> Error {
    Error::InvalidResponse {
        command: command_name(command),
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASIC: &[u8] = &[3, 0x52, 0x30, 0, 0, 1, 0, 0, 0, 4, 0, 3, 0, 0];
    const EXTENDED: &[u8] = &[0, 1, 0, 2, 0, 3, 0, 0, 0, 0, 0xff, 0xe1];

    fn page(index: u16, more: bool) -> Vec<u8> {
        let mut entry = vec![0; 48];
        entry[0] = 48;
        entry[4..12].copy_from_slice(b"DATAmemo");
        entry[42..44].copy_from_slice(&index.to_be_bytes());
        entry[44..].copy_from_slice(b"DB\0\0");
        let mut packet = vec![0x96, 1, 0, 0, 0x20, 52];
        packet.extend(index.to_be_bytes());
        packet.extend([u8::from(more), 1]);
        packet.extend(entry);
        packet
    }

    fn sysinfo_reply(extended: bool) -> Vec<u8> {
        let mut reply = vec![
            0x92,
            if extended { 2 } else { 1 },
            0,
            0,
            0x20,
            BASIC.len() as u8,
        ];
        reply.extend(BASIC);
        if extended {
            reply.extend([0x21, EXTENDED.len() as u8]);
            reply.extend(EXTENDED);
        }
        reply
    }

    #[test]
    fn reads_basic_system_info_and_finishes_an_empty_list() {
        let mut steps = [
            (READ_SYS_INFO, &[0, 1, 0, 4][..], sysinfo_reply(false)),
            (OPEN_CONDUIT, &[][..], vec![0xae, 0, 0, 0]),
            (READ_DB_LIST, &[0x80, 0, 0, 0][..], vec![0x96, 0, 0, 5]),
            (END_OF_SYNC, &[0, 0][..], vec![0xaf, 0, 0, 0]),
        ]
        .into_iter();
        let inventory = collect_inventory(|command, argument| {
            let (expected, payload, result) = steps.next().unwrap();
            assert_eq!(encode(command, argument), encode(expected, payload));
            Ok(result)
        })
        .unwrap();
        assert_eq!(
            inventory.system,
            SystemInfo {
                rom_version: 0x03523000,
                dlp_version: None
            }
        );
        assert!(inventory.databases.is_empty());
        assert!(steps.next().is_none());
    }

    #[test]
    fn advances_by_last_index_and_requires_end_of_sync_success() {
        for end_status in [0, SYNC_ERROR as u8] {
            let mut steps = [
                (READ_SYS_INFO, &[0, 1, 0, 4][..], sysinfo_reply(true)),
                (OPEN_CONDUIT, &[][..], vec![0xae, 0, 0, 0]),
                (READ_DB_LIST, &[0xa0, 0, 0, 0][..], page(3, true)),
                (READ_DB_LIST, &[0xa0, 0, 0, 4][..], page(7, false)),
                (READ_DB_LIST, &[0xa0, 0, 0, 8][..], vec![0x96, 0, 0, 5]),
                (END_OF_SYNC, &[0, 0][..], vec![0xaf, 0, 0, end_status]),
            ]
            .into_iter();
            let result = collect_inventory(|command, argument| {
                let (expected, payload, result) = steps.next().unwrap();
                assert_eq!((command, argument), (expected, payload));
                Ok(result)
            });
            if end_status == 0 {
                let inventory = result.unwrap();
                assert_eq!(inventory.system.dlp_version, Some((1, 2)));
                assert_eq!(inventory.databases.len(), 2);
                assert_eq!(
                    inventory.databases[0],
                    DatabaseInfo {
                        name: b"DB".to_vec(),
                        database_type: *b"DATA",
                        creator: *b"memo",
                    }
                );
            } else {
                assert!(matches!(
                    result,
                    Err(Error::Palm {
                        command: "EndOfSync",
                        status: SYNC_ERROR
                    })
                ));
            }
            assert!(steps.next().is_none());
        }
    }

    #[test]
    fn rejects_truncated_arguments_and_repeated_database_indexes() {
        let mut bytes = page(3, false);
        let arguments = response(READ_DB_LIST, &bytes).unwrap();
        assert!(matches!(
            database_page(&arguments, 4, &mut Vec::new()),
            Err(Error::InvalidResponse {
                reason: "database index did not advance",
                ..
            })
        ));
        bytes.pop();
        assert!(matches!(
            response(READ_DB_LIST, &bytes),
            Err(Error::InvalidResponse {
                reason: "truncated DLP argument",
                ..
            })
        ));
        assert!(matches!(
            system_info(&[BASIC, &EXTENDED[..3]]),
            Err(Error::InvalidResponse {
                reason: "short extended system information",
                ..
            })
        ));
    }
}
