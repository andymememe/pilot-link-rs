//! DLP: Desktop Link Protocol
//!
//! The Desktop Link Protocol (DLP) provides remote access to Palm OS data storage and other subsystems.
//! DLP facilitates efficient data synchronization between desktop (PC, Macintosh, etc.) and Palm OS applications, database backup, installation of code patches, extensions, applications, and other databases, as well as Remote Interapplication Communication (RIAC) and Remote Procedure Calls (RPC).

use std::{
    fmt, io,
    time::{Duration, Instant},
};

use super::{
    net::NetSession,
    padp::Exchange,
    serial::{SerialSession, deadline_after},
    usb::UsbSession,
};

const FILE_OPEN: u8 = 0x44;
const FILE_ATTR: u8 = 0x4c;
const FILE_SIZE: u8 = 0x5c;
const FILE_READ: u8 = 0x47;
const FILE_CLOSE: u8 = 0x45;
const DIR_ENUM: u8 = 0x51;
const VOLUMES: u8 = 0x55;
const VOL_INFO: u8 = 0x56;
const LABEL: u8 = 0x57;
const READ_SYS_INFO: u8 = 0x12;
const READ_STORAGE_INFO: u8 = 0x15;
const READ_DB_LIST: u8 = 0x16;
const OPEN_DB: u8 = 0x17;
const CREATE_DB: u8 = 0x18;
const WRITE_APP: u8 = 0x1c;
const WRITE_SORT: u8 = 0x1e;
const WRITE_RECORD: u8 = 0x21;
const WRITE_RESOURCE: u8 = 0x24;
const CLOSE_DB: u8 = 0x19;
const APP: u8 = 0x1b;
const SORT: u8 = 0x1d;
const RECORD: u8 = 0x20;
const RESOURCE: u8 = 0x23;
const OPEN_INFO: u8 = 0x2b;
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
pub struct StorageInfo {
    pub card: u8,
    pub rom: u32,
    pub ram: u32,
    pub free: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
                match *status {
                    2 if *command == "VFSVolumeEnumerate" => {
                        write!(formatter, " (VFS not supported)")?
                    }
                    5 if *command == "VFSFileOpen" => write!(formatter, " (path not found)")?,
                    SYNC_ERROR => write!(formatter, " (sync error or cancellation)")?,
                    3 | 0x10 => write!(formatter, " (insufficient memory or storage)")?,
                    9 => write!(formatter, " (database already exists)")?,
                    _ => (),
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
        collect_inventory(self.requests(timeout))
    }

    fn requests(
        &mut self,
        timeout: Duration,
    ) -> impl FnMut(u8, &[u8]) -> Result<Vec<u8>, Error> + '_ {
        let mut exchange = Exchange::default();
        requests(timeout, move |data, deadline| {
            exchange.request(&mut self.link, data, deadline)
        })
    }

    /// Check synthetic input and card 0 inventory without creating anything.
    pub fn preflight(mut self, timeout: Duration, databases: &[Database]) -> io::Result<()> {
        let mut request = self.requests(timeout);
        install_batch(&mut request, databases, false)
    }

    /// Create only absent synthetic databases, checking each one before proceeding.
    pub fn install(mut self, timeout: Duration, databases: &[Database]) -> io::Result<()> {
        install_batch(&mut self.requests(timeout), databases, true)
    }

    /// Read eligible RAM databases twice, including private records.
    /// The callback must compare the second pass (true) against the first (false).
    /// Success requires stable inventories and a confirmed EndOfSync.
    pub fn sync_snapshot(
        mut self,
        timeout: Duration,
        mut save: impl FnMut(bool, &Database) -> io::Result<()>,
    ) -> io::Result<(SystemInfo, Vec<Vec<u8>>)> {
        let mut request = self.requests(timeout);
        let (system, entries) = enumerate(&mut request).map_err(io::Error::other)?;
        let mut skipped = Vec::new();
        let result = (|| {
            for check in [false, true] {
                let mut names = std::collections::HashSet::new();
                for entry in &entries {
                    if !names.insert(&entry.info.name) {
                        return Err(io::Error::other("ambiguous inventory"));
                    }
                    if entry.exclusion().is_some() {
                        if !check {
                            skipped.push(entry.info.name.clone());
                        }
                        continue;
                    }
                    save(
                        check,
                        &read_db(&mut request, entry.clone(), false).map_err(io::Error::other)?,
                    )?;
                }
                if database_list(&mut request, &system).map_err(io::Error::other)? != entries {
                    return Err(io::Error::other("Palm inventory changed"));
                }
            }
            Ok(())
        })();
        let end = finish(&mut request).map_err(io::Error::other);
        result?;
        end?;
        Ok((system, skipped))
    }

    /// Read selected RAM databases one at a time. A successful return includes EndOfSync.
    /// The callback receives private records as well as public ones.
    pub fn retrieve(
        mut self,
        timeout: Duration,
        name: Option<&[u8]>,
        save: impl FnMut(&Database) -> io::Result<()>,
        skip: impl FnMut(&[u8], &str),
    ) -> io::Result<()> {
        retrieve(&mut self.requests(timeout), name, save, skip)
    }
}

/// A single DLP operation on either transport. Device writes stay serial-only.
pub enum ReadSession {
    Serial(SerialSession),
    Network(NetSession),
    Usb(UsbSession),
}

fn read_limit(baud: u32, timeout: Duration) -> u32 {
    // Reserve half the 8N1 wire budget for ACKs, framing and handheld latency.
    (timeout.as_millis() * u128::from(baud) / 20_000).clamp(1, u16::MAX as u128) as u32
}

#[test]
fn vfs_serial_budget() {
    assert_eq!(read_limit(9600, Duration::from_secs(30)), 14400);
    assert_eq!(read_limit(115200, Duration::from_secs(30)), 65535);
}

// A FileRead reply is followed by raw data on the same transaction.
pub(super) fn file_count(command: &[u8], reply: &[u8]) -> io::Result<Option<usize>> {
    if command.first() != Some(&FILE_READ) {
        return Ok(None);
    }
    let count = match one(FILE_READ, reply) {
        Err(Error::Palm { .. }) => return Ok(None),
        Ok(bytes) if bytes.len() == 4 => u32::from_be_bytes(bytes.try_into().unwrap()),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid FileRead response",
            ));
        }
    };
    if count == 0
        || command.len() != 12
        || count > u32::from_be_bytes(command[8..].try_into().unwrap())
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid FileRead count",
        ));
    }
    Ok(Some(count as usize))
}

fn requests(
    timeout: Duration,
    mut exchange: impl FnMut(&[u8], Instant) -> io::Result<Vec<u8>>,
) -> impl FnMut(u8, &[u8]) -> Result<Vec<u8>, Error> {
    move |command, argument| {
        let mut reply = deadline_after(timeout)
            .and_then(|deadline| exchange(&encode(command, argument), deadline))
            .map_err(|source| Error::Transport {
                command: command_name(command),
                source,
            })?;
        if command == FILE_READ {
            // The transport validated the count before appending the raw frames.
            let (_, _, payload) =
                argument_header(reply.get(4..).unwrap_or_default()).ok_or_else(|| {
                    one(command, &reply)
                        .err()
                        .unwrap_or_else(|| invalid(command, "missing read count"))
                })?;
            let header = reply.len() - payload.len() + 4;
            one(
                command,
                reply
                    .get(..header)
                    .ok_or_else(|| invalid(command, "missing read count"))?,
            )?;
            return Ok(reply.split_off(header));
        }
        Ok(reply)
    }
}

impl ReadSession {
    fn requests(&mut self, timeout: Duration) -> Box<Request<'_>> {
        match self {
            Self::Serial(session) => Box::new(session.requests(timeout)),
            Self::Network(session) => Box::new(requests(timeout, |data, deadline| {
                session.request(data, deadline)
            })),
            Self::Usb(session) => Box::new(requests(timeout, |data, deadline| {
                session.request(data, deadline)
            })),
        }
    }

    pub fn list_ram_databases(mut self, timeout: Duration) -> Result<Inventory, Error> {
        collect_inventory(self.requests(timeout))
    }

    /// Back up the USB Palm Desktop selection, including private records.
    pub fn backup_palm_desktop(
        mut self,
        timeout: Duration,
        save: impl FnMut(&Database) -> io::Result<()>,
        skip: impl FnMut(&[u8], &str),
    ) -> io::Result<()> {
        if !matches!(self, Self::Usb(_)) {
            return Err(io::Error::other("Palm Desktop backup requires USB"));
        }
        palm_desktop_backup(&mut self.requests(timeout), save, skip)
    }

    pub fn retrieve(
        mut self,
        timeout: Duration,
        name: Option<&[u8]>,
        save: impl FnMut(&Database) -> io::Result<()>,
        skip: impl FnMut(&[u8], &str),
    ) -> io::Result<()> {
        retrieve(&mut self.requests(timeout), name, save, skip)
    }
}

impl super::bluetooth::BluetoothSession {
    fn requests(
        &mut self,
        timeout: Duration,
    ) -> impl FnMut(u8, &[u8]) -> Result<Vec<u8>, Error> + '_ {
        let mut exchange = Exchange::default();
        requests(timeout, move |data, deadline| {
            exchange.request(&mut self.link, data, deadline)
        })
    }

    /// List card 0 RAM databases, then end the Bluetooth HotSync session.
    pub fn list_ram_databases(mut self, timeout: Duration) -> Result<Inventory, Error> {
        collect_inventory(self.requests(timeout))
    }

    /// Read one named database and end the Bluetooth HotSync session.
    pub fn fetch(
        mut self,
        timeout: Duration,
        name: &[u8],
        save: impl FnMut(&Database) -> io::Result<()>,
        skip: impl FnMut(&[u8], &str),
    ) -> io::Result<()> {
        retrieve(&mut self.requests(timeout), Some(name), save, skip)
    }
}

fn palm_desktop_backup(
    request: &mut Request<'_>,
    mut save: impl FnMut(&Database) -> io::Result<()>,
    mut skip: impl FnMut(&[u8], &str),
) -> io::Result<()> {
    let system = begin_inventory(request).map_err(io::Error::other)?;
    let entries = listed_databases(request, &system).map_err(io::Error::other)?;
    let mut selected = Vec::new();
    let mut names = std::collections::HashSet::new();
    // Resolve the whole selection before opening a database. Once a read
    // starts, read_db owns CloseDB and any protocol abort.
    for Listed { header, misc } in entries {
        let name = &header.info.name;
        if name.is_empty() || name.len() > 31 || !names.insert(name.clone()) {
            let _ = request(END_OF_SYNC, &[0, 3]);
            return Err(io::Error::other(
                "invalid or ambiguous Palm Desktop inventory",
            ));
        }
        if let Some(reason) = header.exclusion() {
            skip(name, reason);
        } else if misc & 0x80 != 0 {
            skip(name, "database list misc bit 0x80");
        } else if header.flags & 0x0002 != 0 {
            skip(name, "read-only database");
        } else if header.flags & 0x0008 == 0 {
            skip(name, "backup flag not set");
        } else if header.info.database_type == *b"valt" || header.flags & 0x3000 == 0x3000 {
            let _ = request(END_OF_SYNC, &[0, 3]);
            return Err(io::Error::other(format!(
                "database {} requires special handling or desktop trust",
                name.escape_ascii()
            )));
        } else {
            selected.push(header);
        }
    }
    for header in selected {
        let db = read_db(request, header, true).map_err(io::Error::other)?;
        if let Err(error) = save(&db) {
            let _ = request(END_OF_SYNC, &[0, 3]);
            return Err(error);
        }
    }
    finish(request).map_err(io::Error::other)
}

fn retrieve(
    request: &mut Request<'_>,
    name: Option<&[u8]>,
    mut save: impl FnMut(&Database) -> io::Result<()>,
    mut skip: impl FnMut(&[u8], &str),
) -> io::Result<()> {
    let (_, entries) = enumerate(request).map_err(io::Error::other)?;
    if let Some(name) = name {
        if entries.iter().filter(|e| e.info.name == name).count() != 1 {
            return Err(io::Error::other("database name not found or ambiguous"));
        }
    }
    let mut seen = std::collections::HashSet::new();
    for entry in entries {
        let info = &entry.info;
        if name.is_some_and(|n| n != info.name) {
            continue;
        }
        if let Some(reason) = entry.exclusion() {
            if name.is_none() {
                skip(&info.name, reason);
                continue;
            }
            if entry.pqa() {
                return Err(io::Error::other("PQA is not supported"));
            }
        }
        if !seen.insert(info.name.clone()) {
            return Err(io::Error::other("duplicate database name"));
        }
        let db = read_db(request, entry, true).map_err(io::Error::other)?;
        save(&db)?;
    }
    finish(request).map_err(io::Error::other)
}

#[derive(Debug, PartialEq)]
pub enum VfsEntry {
    Volume(String),
    Directory(String),
    File(String),
}

fn vfs_name(cmd: u8, bytes: &[u8]) -> Result<String, Error> {
    if bytes.is_empty()
        || bytes == b"."
        || bytes == b".."
        || bytes
            .iter()
            .any(|b| !b.is_ascii() || b.is_ascii_control() || matches!(b, b'/' | b'\\'))
    {
        return Err(invalid(cmd, "invalid ASCII path component"));
    }
    Ok(String::from_utf8(bytes.to_vec()).unwrap())
}

fn volumes(request: &mut Request<'_>) -> Result<Vec<(String, [u8; 2])>, Error> {
    let reply = match request(VOLUMES, &[]).and_then(|r| one(VOLUMES, &r).map(Vec::from)) {
        Err(Error::Palm { status: 0x290d, .. }) => return Ok(vec![]),
        other => other?,
    };
    if reply.len() < 2 || reply.len() != 2 + 2 * usize::from(u16_at(&reply, 0)) {
        return Err(invalid(VOLUMES, "invalid volume count"));
    }
    let mut cards = Vec::new();
    for id in reply[2..].chunks_exact(2) {
        let info = request(VOL_INFO, id)?;
        let info = one(VOL_INFO, &info)?;
        if info.len() != 28 {
            return Err(invalid(VOL_INFO, "invalid volume information"));
        }
        let label = request(LABEL, id)?;
        let bytes = one(LABEL, &label)?
            .strip_suffix(&[0])
            .ok_or_else(|| invalid(LABEL, "unterminated label"))?;
        let name = if bytes.is_empty() {
            format!("card{}", u16_at(info, 18))
        } else {
            vfs_name(LABEL, bytes)?
        };
        cards.push((name, id.try_into().unwrap()));
    }
    Ok(cards)
}

fn with_vfs_file<T>(
    request: &mut Request<'_>,
    cards: &[(String, [u8; 2])],
    path: &str,
    run: impl FnOnce(&mut Request<'_>, [u8; 4]) -> Result<T, Error>,
) -> Result<T, Error> {
    let mut parts = path
        .strip_prefix('/')
        .ok_or_else(|| invalid(FILE_OPEN, "expected absolute path"))?
        .split('/');
    let label = parts.next().unwrap();
    let mut matches = cards
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case(label));
    let Some((_, id)) = matches.next() else {
        return Err(invalid(FILE_OPEN, "volume not found"));
    };
    if matches.next().is_some() {
        return Err(invalid(FILE_OPEN, "ambiguous volume"));
    }
    let mut arg = id.to_vec();
    arg.extend([0, 2]); // vfsModeRead
    let rest = parts.collect::<Vec<_>>();
    for part in &rest {
        vfs_name(FILE_OPEN, part.as_bytes())?;
    }
    arg.push(b'/');
    arg.extend(rest.join("/").as_bytes());
    arg.push(0);
    if arg.len() > u16::MAX as usize {
        return Err(invalid(FILE_OPEN, "path too long"));
    }
    let handle = one(FILE_OPEN, &request(FILE_OPEN, &arg)?)?
        .try_into()
        .map_err(|_| invalid(FILE_OPEN, "invalid file handle"))?;
    let result = run(request, handle);
    if matches!(result, Err(Error::Transport { .. })) {
        return result;
    }
    let close = request(FILE_CLOSE, &handle).and_then(|r| expect_no_arguments(FILE_CLOSE, &r));
    if let Err(e @ Error::Transport { .. }) = close {
        return Err(e);
    }
    result.and_then(|value| close.map(|_| value))
}

fn directory(request: &mut Request<'_>, handle: [u8; 4]) -> Result<Vec<VfsEntry>, Error> {
    // Leave eight bytes for the DLP headers within the 16-bit PADP frame.
    const MAX_PAGE: u32 = (u16::MAX as u32 - 8) & !1;
    let mut size = 0x4108u32;
    let mut entries = vec![];
    let mut seen = std::collections::HashSet::new();
    let mut cursor = [0; 4];
    loop {
        if !seen.insert(cursor) {
            return Err(invalid(DIR_ENUM, "repeated directory cursor"));
        }
        let arg = [handle, cursor, size.to_be_bytes()].concat();
        let reply = request(DIR_ENUM, &arg)?;
        let page = match one(DIR_ENUM, &reply) {
            Err(Error::Palm { status: 0x290d, .. }) if entries.is_empty() => return Ok(entries),
            // Some Palm OS drivers read one entry past the page and reject their own cursor.
            Err(Error::Palm { status: 4, .. }) if cursor != [0; 4] && size < MAX_PAGE => {
                size = (size * 2).min(MAX_PAGE);
                cursor = [0; 4];
                seen.clear();
                continue;
            }
            other => other?,
        };
        if page.len() < 8 || page.len() > size as usize {
            return Err(invalid(DIR_ENUM, "invalid directory page size"));
        }
        let prefix = if cursor == [0; 4] { entries.len() } else { 0 };
        cursor = page[..4].try_into().unwrap();
        let count = u32::from_be_bytes(page[4..8].try_into().unwrap());
        let mut data = &page[8..];
        if prefix > 0 && count as usize <= prefix {
            return Err(invalid(DIR_ENUM, "directory retry made no progress"));
        }
        for i in 0..count as usize {
            let (flags, tail) = data
                .split_first_chunk::<4>()
                .ok_or_else(|| invalid(DIR_ENUM, "missing attributes"))?;
            let end = tail
                .iter()
                .position(|b| *b == 0)
                .ok_or_else(|| invalid(DIR_ENUM, "unterminated name"))?;
            let name = vfs_name(DIR_ENUM, &tail[..end])?;
            data = tail
                .get((end + 1).next_multiple_of(2)..)
                .ok_or_else(|| invalid(DIR_ENUM, "missing padding"))?;
            let flags = u32::from_be_bytes(*flags);
            let attrs = if flags & 0xffff == 0 {
                flags >> 16
            } else {
                flags
            };
            let entry = if attrs & 16 != 0 {
                VfsEntry::Directory(name)
            } else {
                VfsEntry::File(name)
            };
            if i >= prefix {
                entries.push(entry);
            } else if entries[i] != entry {
                return Err(invalid(DIR_ENUM, "directory changed during retry"));
            }
        }
        if !data.is_empty() {
            return Err(invalid(DIR_ENUM, "trailing directory data"));
        }
        if cursor == [255; 4] {
            return Ok(entries);
        }
        if count == 0 {
            return Err(invalid(DIR_ENUM, "empty nonterminal page"));
        }
    }
}

fn vfs<T>(
    request: &mut Request<'_>,
    run: impl FnOnce(&mut Request<'_>, &[(String, [u8; 2])]) -> Result<T, Error>,
) -> Result<T, Error> {
    begin_inventory(request)?;
    let result = volumes(request).and_then(|cards| run(request, &cards));
    if matches!(result, Err(Error::Transport { .. })) {
        return result;
    }
    let end = finish(request);
    result.and_then(|value| end.map(|_| value))
}

fn copy_vfs(
    request: &mut Request<'_>,
    handle: [u8; 4],
    limit: u32,
    out: &mut impl io::Write,
) -> Result<io::Result<()>, Error> {
    let mut field = |cmd| {
        let reply = request(cmd, &handle)?;
        let bytes = one(cmd, &reply)?
            .try_into()
            .map_err(|_| invalid(cmd, "expected four bytes"))?;
        Ok::<_, Error>(u32::from_be_bytes(bytes))
    };
    let attrs = field(FILE_ATTR)?;
    if attrs & 0x00100010 != 0 {
        return Err(invalid(FILE_ATTR, "cannot fetch a directory"));
    }
    let mut left = field(FILE_SIZE)?;
    while left > 0 {
        let n = left.min(limit);
        let data = request(FILE_READ, &[handle, n.to_be_bytes()].concat())?;
        if data.is_empty() || data.len() > n as usize {
            return Err(invalid(FILE_READ, "invalid data length"));
        }
        if let Err(e) = out.write_all(&data) {
            return Ok(Err(e));
        }
        left -= data.len() as u32;
    }
    Ok(out.flush())
}

impl ReadSession {
    pub fn fetch_vfs(
        mut self,
        timeout: Duration,
        path: &str,
        name: &str,
        out: &mut impl io::Write,
    ) -> io::Result<()> {
        let limit = match &self {
            Self::Serial(s) => read_limit(s.baud_rate(), timeout),
            Self::Usb(s) if s.uses_padp() => u16::MAX as u32,
            _ => 65536,
        };
        vfs_name(FILE_OPEN, name.as_bytes()).map_err(io::Error::other)?;
        vfs(&mut self.requests(timeout), |request, cards| {
            with_vfs_file(
                request,
                cards,
                &format!("{path}/{name}"),
                |request, handle| copy_vfs(request, handle, limit, out),
            )
        })
        .map_err(io::Error::other)?
    }

    pub fn list_vfs(mut self, timeout: Duration, path: &str) -> Result<Vec<VfsEntry>, Error> {
        vfs(&mut self.requests(timeout), |request, cards| {
            if path == "/" {
                return Ok(cards
                    .iter()
                    .map(|(name, _)| VfsEntry::Volume(name.clone()))
                    .collect());
            }
            with_vfs_file(request, cards, path, directory)
        })
    }

    pub fn storage_info(mut self, timeout: Duration) -> Result<Vec<StorageInfo>, Error> {
        storage_info(&mut self.requests(timeout))
    }
}

#[test]
fn vfs_write_failure_still_closes() {
    let mut calls = vec![];
    let mut request = |cmd, _: &[u8]| {
        calls.push(cmd);
        Ok(match cmd {
            FILE_READ => vec![1],
            FILE_CLOSE => vec![0xc5, 0, 0, 0],
            _ => vec![cmd | 128, 1, 0, 0, 32, 4, 0, 0, 0, 1],
        })
    };
    let mut out = &mut [][..];
    let result = with_vfs_file(
        &mut request,
        &[("card1".into(), [0, 1])],
        "/card1/test",
        |r, h| copy_vfs(r, h, 1, &mut out),
    )
    .unwrap();
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::WriteZero);
    assert_eq!(
        calls,
        [FILE_OPEN, FILE_ATTR, FILE_SIZE, FILE_READ, FILE_CLOSE]
    );
}

#[test]
fn vfs_unlabelled_card_uses_slot_and_rejects_ambiguity() {
    let mut info = vec![0xd9, 1, 0, 0, 32, 28];
    info.resize(34, 0);
    info[25] = 1;
    let cards = volumes(&mut |cmd, _| {
        Ok(match cmd {
            VOLUMES => vec![0xd5, 1, 0, 0, 32, 4, 0, 1, 0, 3],
            VOL_INFO => info.clone(),
            LABEL => vec![0xd7, 1, 0, 0, 32, 1, 0],
            _ => panic!(),
        })
    })
    .unwrap();
    assert_eq!(cards[0].0, "card1");
    assert!(
        with_vfs_file(
            &mut |_, _| panic!(),
            &[cards[0].clone(), cards[0].clone()],
            "/card1",
            directory
        )
        .is_err()
    );
}

#[test]
fn vfs_directory_rejects_malformed_pages() {
    let mut page = vec![
        0xd1, 1, 0, 0, 32, 14, 255, 255, 255, 255, 0, 0, 0, 1, 0, 16, 0, 0, b'A', 0,
    ];
    assert_eq!(
        directory(&mut |_, _| Ok(page.clone()), [0; 4]).unwrap(),
        [VfsEntry::Directory("A".into())]
    );
    page[6..10].fill(0);
    assert!(directory(&mut |_, _| Ok(page.clone()), [0; 4]).is_err());
    page.pop();
    assert!(directory(&mut |_, _| Ok(page.clone()), [0; 4]).is_err());
    assert!(one(VOL_INFO, &[0xd9, 1, 0, 0, 32, 0]).is_ok());
    assert!(one(LABEL, &[0xd9, 1, 0, 0, 32, 0]).is_err());
}

fn collect_inventory(
    mut request: impl FnMut(u8, &[u8]) -> Result<Vec<u8>, Error>,
) -> Result<Inventory, Error> {
    let (system, entries) = enumerate(&mut request)?;
    finish(&mut request)?;
    Ok(Inventory {
        system,
        databases: entries.into_iter().map(|e| e.info).collect(),
    })
}

type Request<'a> = dyn FnMut(u8, &[u8]) -> Result<Vec<u8>, Error> + 'a;

fn finish(request: &mut Request<'_>) -> Result<(), Error> {
    expect_no_arguments(END_OF_SYNC, &request(END_OF_SYNC, &[0, 0])?)
}

fn begin_inventory(request: &mut Request<'_>) -> Result<SystemInfo, Error> {
    let info = request(READ_SYS_INFO, &[0, 1, 0, 4])?;
    let system = system_info(&response(READ_SYS_INFO, &info)?)?;
    expect_no_arguments(OPEN_CONDUIT, &request(OPEN_CONDUIT, &[])?)?;

    Ok(system)
}

fn storage_info(request: &mut Request<'_>) -> Result<Vec<StorageInfo>, Error> {
    let system = begin_inventory(request)?;
    let mut cards = Vec::new();
    let mut start = 0;
    let bad = |reason| invalid(READ_STORAGE_INFO, reason);
    loop {
        let reply = request(READ_STORAGE_INFO, &[start, 0])?;
        let args = match response(READ_STORAGE_INFO, &reply) {
            // HandEra 330 and CLIÉ T615C set more on card 0, then return bare NotFound for card 1.
            Err(Error::Palm {
                status: NOT_FOUND, ..
            }) if start == 1
                && reply.len() == 4
                && matches!(system.rom_version, 0x03523000 | 0x04103000)
                && system.dlp_version == Some((1, 2)) =>
            {
                break;
            }
            other => other?,
        };
        // DLP 1.1 adds a separate database-count argument.
        let page = match args.as_slice() {
            [page] => page,
            [page, counts] if counts.len() == 20 => page,
            _ => return Err(bad("invalid storage arguments")),
        };
        let Some((&[last, more, _, count], mut entries)) = page.split_first_chunk::<4>() else {
            return Err(bad("short storage header"));
        };
        if count == 0 {
            return Err(bad("empty storage page"));
        }
        for _ in 0..count {
            let Some(&size) = entries.first() else {
                return Err(bad("missing card"));
            };
            let (entry, rest) = entries
                .split_at_checked(usize::from(size))
                .ok_or_else(|| bad("truncated card"))?;
            if size < 26
                || size % 2 != 0
                || 26 + usize::from(entry[24]) + usize::from(entry[25]) > entry.len()
            {
                return Err(bad("invalid card size"));
            }
            let card = entry[1];
            if card < start
                || cards
                    .last()
                    .is_some_and(|prev: &StorageInfo| prev.card >= card)
            {
                return Err(bad("card number did not advance"));
            }
            let rom = u32::from_be_bytes(entry[12..16].try_into().unwrap());
            let ram = u32::from_be_bytes(entry[16..20].try_into().unwrap());
            let free = u32::from_be_bytes(entry[20..24].try_into().unwrap());
            if free > ram {
                return Err(bad("free RAM exceeds total RAM"));
            }
            cards.push(StorageInfo {
                card,
                rom,
                ram,
                free,
            });
            entries = rest;
        }
        if !entries.is_empty() || cards.last().unwrap().card != last {
            return Err(bad("inconsistent storage page"));
        }
        if more == 0 {
            break;
        }
        start = last
            .checked_add(1)
            .ok_or_else(|| bad("card number overflow"))?;
    }
    finish(request)?;
    Ok(cards)
}

fn enumerate(request: &mut Request<'_>) -> Result<(SystemInfo, Vec<Header>), Error> {
    let system = begin_inventory(request)?;
    let entries = database_list(request, &system)?;
    Ok((system, entries))
}

fn database_list(request: &mut Request<'_>, system: &SystemInfo) -> Result<Vec<Header>, Error> {
    Ok(listed_databases(request, system)?
        .into_iter()
        .map(|e| e.header)
        .collect())
}

// The list-only byte is not part of the exported PDB/PRC header.
struct Listed {
    header: Header,
    misc: u8,
}

fn listed_databases(request: &mut Request<'_>, system: &SystemInfo) -> Result<Vec<Listed>, Error> {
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

    Ok(databases)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub info: DatabaseInfo,
    pub flags: u16,
    pub version: u16,
    pub modification: u32,
    pub dates: [[u8; 8]; 3],
}
impl Header {
    fn pqa(&self) -> bool {
        self.flags & 0x201 == 0x200 && self.info.database_type == *b"pqa "
    }
    fn exclusion(&self) -> Option<&'static str> {
        if self.pqa() {
            Some("unsupported PQA")
        } else if self.info.name == b"Unsaved Preferences" {
            Some("unsaved preferences")
        } else if matches!(
            &self.info.creator,
            b"ppp_" | b"u8EZ" | b"PMHa" | b"PMNe" | b"Fnt1" | b"modm" | b"a68k"
        ) {
            Some("system creator")
        } else {
            None
        }
    }
}

#[derive(Debug)]
pub struct Database {
    pub header: Header,
    pub app: Vec<u8>,
    pub sort: Vec<u8>,
    pub items: Vec<Item>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Item {
    Record {
        uid: u32,
        attributes: u8,
        category: u8,
        data: Vec<u8>,
    },
    Resource {
        kind: [u8; 4],
        id: u16,
        data: Vec<u8>,
    },
}

impl Database {
    /// The M5 test corpus uses DATA databases and non-executable TEST resources.
    pub fn validate_install(&self) -> io::Result<()> {
        let h = &self.header;
        if h.info.database_type != *b"DATA"
            || !matches!(&h.info.creator, b"M4aa" | b"M5aa")
            || h.flags & !9 != 0
            || h.info.name.is_empty()
            || h.info.name.len() > 31
            || h.info
                .name
                .iter()
                .any(|b| !b.is_ascii_graphic() && *b != b' ')
            || h.exclusion().is_some()
        {
            return Err(io::Error::other(
                "expected synthetic DATA database (M4aa or M5aa)",
            ));
        }
        // Classic PADP's 16-bit size includes DLP headers and argument metadata.
        if self.app.len() > 65535 - 10 || self.sort.len() > 65535 - 10 {
            return Err(io::Error::other(
                "information block too large for classic DLP",
            ));
        }
        for item in &self.items {
            match item {
                Item::Record {
                    uid,
                    attributes,
                    category,
                    data,
                } if h.flags & 1 == 0
                    && (1..=0xffffff).contains(uid)
                    && *category < 16
                    && attributes & !0x50 == 0
                    && data.len() <= 65535 - 14 => {}
                Item::Resource { kind, data, .. }
                    if h.flags & 1 != 0 && kind == b"TEST" && data.len() <= 65535 - 16 => {}
                _ => return Err(io::Error::other("unsupported or oversized synthetic item")),
            }
        }
        Ok(())
    }
}

fn install_batch(request: &mut Request<'_>, databases: &[Database], apply: bool) -> io::Result<()> {
    let system = match preflight(request, databases) {
        Ok(system) => system,
        Err(e) => {
            if e.get_ref()
                .and_then(|v| v.downcast_ref::<Error>())
                .is_none()
            {
                let _ = finish(request);
            }
            return Err(io::Error::other(format!(
                "preflight rejected, {} not started: {e}",
                databases.len()
            )));
        }
    };
    if apply {
        for (index, db) in databases.iter().enumerate() {
            if let Err(e) = create_and_verify(request, &system, db) {
                // A Palm error is a completed transaction. On lost transport,
                // drop the session without reusing an uncertain transaction ID.
                if let Error::Palm { status, .. } = &e {
                    let reason = if matches!(status, 3 | 0x10) { 1 } else { 3 };
                    let _ = request(END_OF_SYNC, &[0, reason]);
                }
                return Err(io::Error::other(format!(
                    "{index} verified, {} possibly partial, {} not started: {e}",
                    String::from_utf8_lossy(&db.header.info.name),
                    databases.len() - index - 1
                )));
            }
        }
    }
    finish(request).map_err(|e| {
        io::Error::other(format!(
            "{} verified, session completion unknown: {e}",
            if apply { databases.len() } else { 0 }
        ))
    })
}

fn preflight(request: &mut Request<'_>, databases: &[Database]) -> io::Result<SystemInfo> {
    let (system, entries) = enumerate(request).map_err(io::Error::other)?;
    if system.rom_version != 0x03523000 || system.dlp_version != Some((1, 2)) {
        return Err(io::Error::other("expected Palm OS 3.5.2 with DLP 1.2"));
    }
    let mut names = std::collections::HashSet::new();
    for entry in entries {
        let name = entry.info.name;
        if name.is_empty() || name.len() > 31 || !names.insert(name.to_ascii_lowercase()) {
            return Err(io::Error::other("ambiguous target inventory"));
        }
    }
    for db in databases {
        db.validate_install()?;
        if !names.insert(db.header.info.name.to_ascii_lowercase()) {
            return Err(io::Error::other(format!(
                "database already exists: {}",
                String::from_utf8_lossy(&db.header.info.name)
            )));
        }
    }
    Ok(system)
}

fn write_contents(request: &mut Request<'_>, handle: u8, db: &Database) -> Result<(), Error> {
    for (command, block) in [(WRITE_APP, &db.app), (WRITE_SORT, &db.sort)] {
        if !block.is_empty() {
            let mut args = vec![handle, 0];
            args.extend((block.len() as u16).to_be_bytes());
            args.extend(block);
            expect_no_arguments(command, &request(command, &args)?)?;
        }
    }
    for item in &db.items {
        match item {
            Item::Record {
                uid,
                attributes,
                category,
                data,
            } => {
                let mut args = vec![handle, 0x80];
                args.extend(uid.to_be_bytes());
                args.extend([*attributes, *category]);
                args.extend(data);
                let reply = request(WRITE_RECORD, &args)?;
                if one(WRITE_RECORD, &reply)? != uid.to_be_bytes() {
                    return Err(invalid(WRITE_RECORD, "record UID changed"));
                }
            }
            Item::Resource { kind, id, data } => {
                let mut args = vec![handle, 0];
                args.extend(kind);
                args.extend(id.to_be_bytes());
                args.extend((data.len() as u16).to_be_bytes());
                args.extend(data);
                expect_no_arguments(WRITE_RESOURCE, &request(WRITE_RESOURCE, &args)?)?;
            }
        }
    }
    Ok(())
}

fn create_and_verify(
    request: &mut Request<'_>,
    system: &SystemInfo,
    db: &Database,
) -> Result<(), Error> {
    let h = &db.header;
    let mut args = h.info.creator.to_vec();
    args.extend(h.info.database_type);
    args.extend([0, 0]);
    args.extend(h.flags.to_be_bytes());
    args.extend(h.version.to_be_bytes());
    args.extend(&h.info.name);
    args.push(0);
    let reply = request(CREATE_DB, &args)?;
    let &[handle] = one(CREATE_DB, &reply)? else {
        return Err(invalid(CREATE_DB, "expected handle"));
    };
    let written = write_contents(request, handle, db);
    // After a transport failure the transaction may still be outstanding.
    if matches!(written, Err(Error::Transport { .. })) {
        return written;
    }
    let closed = request(CLOSE_DB, &[handle]).and_then(|r| expect_no_arguments(CLOSE_DB, &r));
    if matches!(closed, Err(Error::Transport { .. })) {
        return closed;
    }
    written?;
    closed?;
    let mut entries = database_list(request, system)?
        .into_iter()
        .filter(|e| e.info.name == h.info.name);
    let entry = entries
        .next()
        .ok_or_else(|| invalid(READ_DB_LIST, "missing new database"))?;
    if entries.next().is_some()
        || entry.info != h.info
        || entry.version != h.version
        || entry.flags & !0x8002 != h.flags
    {
        return Err(invalid(READ_DB_LIST, "database metadata mismatch"));
    }
    let copy = read_db(request, entry, false)?;
    if copy.app != db.app || copy.sort != db.sort || copy.items != db.items {
        return Err(invalid(CREATE_DB, "read-back contents differ"));
    }
    Ok(())
}

fn one(command: u8, bytes: &[u8]) -> Result<&[u8], Error> {
    match response(command, bytes)?.as_slice() {
        [arg] => Ok(arg),
        _ => Err(invalid(command, "expected one argument")),
    }
}

fn read_db(request: &mut Request<'_>, header: Header, for_export: bool) -> Result<Database, Error> {
    let name = &header.info.name;
    if name.is_empty() || name.len() > 31 {
        return Err(invalid(READ_DB_LIST, "invalid Palm name"));
    }
    let args = [&[0, 0x90][..], name, &[0]].concat();
    let reply = request(OPEN_DB, &args)?;
    let &[handle] = one(OPEN_DB, &reply)? else {
        return Err(invalid(OPEN_DB, "expected database handle"));
    };
    let result = contents(request, header, handle);
    let closed = request(CLOSE_DB, &[handle]).and_then(|r| expect_no_arguments(CLOSE_DB, &r));
    // A rejected reply still leaves the handheld waiting after CloseDB.
    // Write and verification sessions own their own EndOfSync.
    if for_export && closed.is_ok() && matches!(&result, Err(Error::InvalidResponse { .. })) {
        let _ = request(END_OF_SYNC, &[0, 3]);
    }
    let mut db = result?;
    closed?;
    if for_export {
        // PDB stores the category in the low nibble, losing DLP's archive bit.
        const DELETED_OR_ARCHIVED: u8 = 0x80 | 0x08;
        db.items.retain(|item| {
            !matches!(item, Item::Record { attributes, .. } if attributes & DELETED_OR_ARCHIVED != 0)
        });
    }
    Ok(db)
}

fn contents(request: &mut Request<'_>, header: Header, handle: u8) -> Result<Database, Error> {
    let reply = request(OPEN_INFO, &[handle])?;
    let count = u16::from_be_bytes(
        one(OPEN_INFO, &reply)?
            .try_into()
            .map_err(|_| invalid(OPEN_INFO, "invalid item count"))?,
    );
    let app = read_part(request, handle, APP, 0)?.1;
    let sort = read_part(request, handle, SORT, 0)?.1;
    let mut items = Vec::with_capacity(count.into());
    let command = if header.flags & 1 != 0 {
        RESOURCE
    } else {
        RECORD
    };
    let mut size = app.len() + sort.len();
    for index in 0..count {
        let (h, data) = read_part(request, handle, command, index)?;
        size += data.len();
        // Bound memory even if a peer advertises 65535 maximal records.
        if size > 64 * 1024 * 1024 {
            return Err(invalid(command, "database exceeds 64 MiB"));
        }
        items.push(if command == RESOURCE {
            Item::Resource {
                kind: h[..4].try_into().unwrap(),
                id: u16_at(&h, 4),
                data,
            }
        } else {
            Item::Record {
                uid: u32::from_be_bytes(h[..4].try_into().unwrap()),
                attributes: h[8],
                category: h[9],
                data,
            }
        })
    }
    Ok(Database {
        header,
        app,
        sort,
        items,
    })
}

// DLP 1.2 returns total size in every reply. Leave room for DLP and PADP headers.
fn read_part(
    request: &mut Request<'_>,
    handle: u8,
    command: u8,
    index: u16,
) -> Result<([u8; 10], Vec<u8>), Error> {
    let block = matches!(command, APP | SORT);
    let mut data = Vec::new();
    let mut header = [0; 10];
    const CHUNK: u16 = 16384;
    loop {
        let mut args = vec![handle, 0];
        if !block {
            args.extend(index.to_be_bytes())
        }
        args.extend((data.len() as u16).to_be_bytes());
        args.extend(CHUNK.to_be_bytes());
        let reply = request(command, &args)?;
        let arg = match one(command, &reply) {
            Err(Error::Palm {
                status: NOT_FOUND, ..
            }) if block && data.is_empty() => return Ok((header, data)),
            other => other?,
        };
        let (h, bytes) = arg
            .split_at_checked(if block { 2 } else { 10 })
            .ok_or_else(|| invalid(command, "short item header"))?;
        let offset = match command {
            RECORD => 4,
            RESOURCE => 6,
            _ => 0,
        };
        if !block && u16_at(h, offset) != index {
            return Err(invalid(command, "wrong item index"));
        }
        if !data.is_empty() && h != &header[..h.len()] {
            return Err(invalid(command, "item changed during transfer"));
        }
        header[..h.len()].copy_from_slice(h);
        let total = usize::from(u16_at(h, if block { 0 } else { offset + 2 }));
        if bytes.len() != (total - data.len()).min(usize::from(CHUNK)) {
            return Err(invalid(command, "incomplete or oversized item"));
        }
        data.extend(bytes);
        if data.len() == total {
            return Ok((header, data));
        }
    }
}

fn encode(command: u8, argument: &[u8]) -> Vec<u8> {
    if argument.is_empty() {
        return vec![command, 0];
    }
    if argument.len() > 255 {
        let mut bytes = vec![command, 1, 0xa0, 0];
        bytes.extend((argument.len() as u16).to_be_bytes());
        bytes.extend(argument);
        return bytes;
    }
    // ReadRecord by index uses the second request argument ID.
    let mut bytes = vec![
        command,
        1,
        if command == RECORD { 0x21 } else { 0x20 },
        argument.len() as u8,
    ];
    bytes.extend_from_slice(argument);
    bytes
}

fn response(command: u8, bytes: &[u8]) -> Result<Vec<&[u8]>, Error> {
    let Some((&[reply, count, high, low], mut payload)) = bytes.split_first_chunk::<4>() else {
        return Err(invalid(command, "short DLP header"));
    };
    // SJ30 returns VolumeSize's reply code for VolumeInfo.
    if reply != (command | 0x80) && !(command == VOL_INFO && reply == 0xd9) {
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
    databases: &mut Vec<Listed>,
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
        databases.push(Listed {
            misc: entry[1],
            header: Header {
                flags: u16_at(entry, 2),
                version: u16_at(entry, 12),
                modification: u32::from_be_bytes(entry[14..18].try_into().unwrap()),
                dates: std::array::from_fn(|i| entry[18 + i * 8..26 + i * 8].try_into().unwrap()),
                info: DatabaseInfo {
                    name: name[..end].to_vec(),
                    database_type: entry[4..8].try_into().unwrap(),
                    creator: entry[8..12].try_into().unwrap(),
                },
            },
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
        FILE_ATTR => "VFSFileGetAttributes",
        FILE_SIZE => "VFSFileSize",
        FILE_READ => "VFSFileRead",
        FILE_OPEN => "VFSFileOpen",
        FILE_CLOSE => "VFSFileClose",
        DIR_ENUM => "VFSDirEntryEnumerate",
        VOLUMES => "VFSVolumeEnumerate",
        VOL_INFO => "VFSVolumeInfo",
        LABEL => "VFSVolumeGetLabel",
        READ_SYS_INFO => "ReadSysInfo",
        READ_STORAGE_INFO => "ReadStorageInfo",
        READ_DB_LIST => "ReadDBList",
        OPEN_DB => "OpenDB",
        CREATE_DB => "CreateDB",
        WRITE_APP => "WriteAppBlock",
        WRITE_SORT => "WriteSortBlock",
        WRITE_RECORD => "WriteRecord",
        WRITE_RESOURCE => "WriteResource",
        CLOSE_DB => "CloseDB",
        OPEN_INFO => "ReadOpenDBInfo",
        APP => "ReadAppBlock",
        SORT => "ReadSortBlock",
        RECORD => "ReadRecord",
        RESOURCE => "ReadResource",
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

    fn storage_page(numbers: &[u8], more: bool) -> Vec<u8> {
        let mut p = vec![
            0x95,
            2,
            0,
            0,
            32,
            (4 + 28 * numbers.len()) as u8,
            *numbers.last().unwrap(),
            more as u8,
            0,
            numbers.len() as u8,
        ];
        for &number in numbers {
            p.extend([28, number]);
            p.extend([0; 10]);
            p.extend(u32::MAX.to_be_bytes());
            p.extend(100u32.to_be_bytes());
            p.extend(25u32.to_be_bytes());
            p.extend([1, 0, b'A', 0]);
        }
        p.extend([33, 20]);
        p.extend([0; 20]);
        p
    }

    #[test]
    fn storage_info_reads_all_cards_and_finishes() {
        let mut steps = [
            (READ_SYS_INFO, &[0, 1, 0, 4][..], sysinfo_reply(true)),
            (OPEN_CONDUIT, &[], vec![0xae, 0, 0, 0]),
            (READ_STORAGE_INFO, &[0, 0], storage_page(&[0, 1], true)),
            (READ_STORAGE_INFO, &[2, 0], storage_page(&[2], false)),
            (END_OF_SYNC, &[0, 0], vec![0xaf, 0, 0, 0]),
        ]
        .into_iter();
        let cards = storage_info(&mut |cmd, arg| {
            let (expected, payload, reply) = steps.next().unwrap();
            assert_eq!((cmd, arg), (expected, payload));
            Ok(reply)
        })
        .unwrap();
        assert!(steps.next().is_none());
        assert_eq!(
            cards,
            [0, 1, 2].map(|card| StorageInfo {
                card,
                rom: u32::MAX,
                ram: 100,
                free: 25
            })
        );
    }

    #[test]
    fn storage_info_handera_probes_card_one_and_requires_finish() {
        check_storage_probe(sysinfo_reply(true));
    }

    #[test]
    fn storage_info_sony_t615c_probes_card_one_and_requires_finish() {
        let mut sony = sysinfo_reply(true);
        sony[6..10].copy_from_slice(&0x04103000u32.to_be_bytes());
        check_storage_probe(sony);
    }

    fn check_storage_probe(info: Vec<u8>) {
        for status in [0, 2] {
            let mut steps = [
                (READ_SYS_INFO, &[0, 1, 0, 4][..], info.clone()),
                (OPEN_CONDUIT, &[], vec![0xae, 0, 0, 0]),
                (READ_STORAGE_INFO, &[0, 0], storage_page(&[0], true)),
                (READ_STORAGE_INFO, &[1, 0], vec![0x95, 0, 0, 5]),
                (END_OF_SYNC, &[0, 0], vec![0xaf, 0, 0, status]),
            ]
            .into_iter();
            let result = storage_info(&mut |cmd, arg| {
                let (expected, payload, reply) = steps.next().unwrap();
                assert_eq!((cmd, arg), (expected, payload));
                Ok(reply)
            });
            if status == 0 {
                let cards = result.unwrap();
                assert_eq!(cards.len(), 1);
                assert_eq!(cards[0].card, 0);
            } else {
                assert!(matches!(
                    result,
                    Err(Error::Palm {
                        command: "EndOfSync",
                        status: 2
                    })
                ));
            }
            assert!(steps.next().is_none());
        }
    }

    #[test]
    fn storage_info_does_not_hide_other_lookup_errors() {
        let missing = vec![0x95, 0, 0, 5];
        let mut other_rom = sysinfo_reply(true);
        other_rom[6] = 4;
        for (info, first, last) in [
            (sysinfo_reply(true), vec![], missing.clone()),
            (other_rom, vec![0], missing.clone()),
            (sysinfo_reply(false), vec![0], missing.clone()),
            (sysinfo_reply(true), vec![0, 1], missing),
            (sysinfo_reply(true), vec![0], vec![0x95, 0, 0, 2]),
            (sysinfo_reply(true), vec![0], vec![0x95, 1, 0, 5, 32, 0]),
            (sysinfo_reply(true), vec![0], vec![0x95, 0, 0]),
        ] {
            let mut replies = vec![info, vec![0xae, 0, 0, 0]];
            if !first.is_empty() {
                replies.push(storage_page(&first, true));
            }
            replies.push(last);
            let mut replies = replies.into_iter();
            assert!(
                storage_info(&mut |cmd, _| {
                    assert_ne!(cmd, END_OF_SYNC);
                    Ok(replies.next().unwrap())
                })
                .is_err()
            );
            assert!(replies.next().is_none());
        }
    }

    #[test]
    fn storage_info_rejects_invalid_pages_and_failed_finish() {
        for (index, value) in [(9, 0), (10, 30), (34, 8), (33, 101), (6, 1), (7, 1)] {
            let mut page = storage_page(&[0], false);
            page[index] = value;
            let mut replies = [
                sysinfo_reply(false),
                vec![0xae, 0, 0, 0],
                page,
                storage_page(&[0], false),
            ]
            .into_iter();
            assert!(
                storage_info(&mut |cmd, _| {
                    assert_ne!(cmd, END_OF_SYNC);
                    Ok(replies.next().unwrap())
                })
                .is_err()
            );
        }
        for (page, expected) in [
            (storage_page(&[0, 0], false), READ_STORAGE_INFO),
            (storage_page(&[255], true), READ_STORAGE_INFO),
            (storage_page(&[0], false), END_OF_SYNC),
        ] {
            let mut replies = [
                sysinfo_reply(false),
                vec![0xae, 0, 0, 0],
                page,
                vec![0xaf, 0, 0, 2],
            ]
            .into_iter();
            let mut last = 0;
            assert!(
                storage_info(&mut |cmd, _| {
                    last = cmd;
                    Ok(replies.next().unwrap())
                })
                .is_err()
            );
            assert_eq!(last, expected);
        }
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

    #[test]
    fn palm_desktop_applies_list_metadata_before_opening() {
        for (name, flags, misc, kind, expected) in [
            (
                "WiFiCoreLib",
                0x43u16,
                0x40,
                b"libr",
                Some("read-only database"),
            ),
            ("WiFiCoreLib", 9, 0x40, b"libr", None),
            ("DB", 8, 0x40, b"DATA", None),
            ("DB", 8, 0xc0, b"DATA", Some("database list misc bit 0x80")),
            ("DB", 0, 0x40, b"DATA", Some("backup flag not set")),
            (
                "Unsaved Preferences",
                8,
                0,
                b"DATA",
                Some("unsaved preferences"),
            ),
            ("DB", 0x208, 0, b"pqa ", Some("unsupported PQA")),
        ] {
            let mut packet = page(0, false);
            packet.truncate(54);
            packet.extend(name.as_bytes());
            packet.push(0);
            packet[5] = (packet.len() - 6) as u8;
            packet[10] = (packet.len() - 10) as u8;
            packet[11] = misc;
            packet[12..14].copy_from_slice(&flags.to_be_bytes());
            packet[14..18].copy_from_slice(kind);
            let mut saved = 0;
            let mut skipped = None;
            let mut commands = vec![];
            palm_desktop_backup(
                &mut |cmd, args| {
                    commands.push(cmd);
                    Ok(match cmd {
                        READ_SYS_INFO => sysinfo_reply(true),
                        OPEN_CONDUIT => vec![0xae, 0, 0, 0],
                        READ_DB_LIST if args[3] == 0 => packet.clone(),
                        READ_DB_LIST => vec![0x96, 0, 0, 5],
                        OPEN_DB => {
                            assert_eq!(args, [&[0, 0x90][..], name.as_bytes(), &[0]].concat());
                            vec![0x97, 1, 0, 0, 0x20, 1, 7]
                        }
                        OPEN_INFO => vec![0xab, 1, 0, 0, 0x20, 2, 0, 0],
                        APP | SORT => vec![cmd | 0x80, 0, 0, 5],
                        CLOSE_DB | END_OF_SYNC => vec![cmd | 0x80, 0, 0, 0],
                        _ => panic!("unexpected command {cmd}"),
                    })
                },
                |db| {
                    assert_eq!(db.header.info.name, name.as_bytes());
                    saved += 1;
                    Ok(())
                },
                |n, reason| {
                    assert_eq!(n, name.as_bytes());
                    skipped = Some(reason.to_owned());
                },
            )
            .unwrap();
            assert_eq!(skipped.as_deref(), expected);
            assert_eq!(saved, usize::from(expected.is_none()));
            assert_eq!(commands.contains(&OPEN_DB), expected.is_none());
            assert_eq!(commands.last(), Some(&END_OF_SYNC));
        }
    }

    #[test]
    fn palm_desktop_checks_all_pages_before_saving_and_finishes_empty_lists() {
        for special in [None, Some((b"valt", 8u16)), Some((b"DATA", 0x3008))] {
            let mut ends = 0;
            let result = palm_desktop_backup(
                &mut |cmd, args| {
                    Ok(match cmd {
                        READ_SYS_INFO => sysinfo_reply(true),
                        OPEN_CONDUIT => vec![0xae, 0, 0, 0],
                        READ_DB_LIST if special.is_some() && args[3] < 2 => {
                            let mut db = page(args[3].into(), args[3] == 0);
                            db[13] = 8;
                            if args[3] == 1 {
                                let (kind, flags) = special.unwrap();
                                db[12..14].copy_from_slice(&flags.to_be_bytes());
                                db[14..18].copy_from_slice(kind);
                                db[54] = b'X';
                            }
                            db
                        }
                        READ_DB_LIST => vec![0x96, 0, 0, 5],
                        END_OF_SYNC => {
                            ends += 1;
                            assert_eq!(args, [0, if special.is_some() { 3 } else { 0 }]);
                            vec![0xaf, 0, 0, 0]
                        }
                        _ => panic!("unexpected command {cmd}"),
                    })
                },
                |_| panic!("not preflighted"),
                |_, _| panic!("unexpected skip"),
            );
            assert_eq!(ends, 1);
            if special.is_some() {
                assert!(result.unwrap_err().to_string().contains("special handling"));
            } else {
                result.unwrap();
            }
        }
    }

    #[test]
    fn exports_skip_archived_and_deleted_records_not_high_categories() {
        for profile in [false, true] {
            let mut packet = page(0, false);
            packet[13] = 8;
            let mut request = |cmd, args: &[u8]| {
                Ok(match cmd {
                    READ_SYS_INFO => sysinfo_reply(true),
                    OPEN_CONDUIT => vec![0xae, 0, 0, 0],
                    READ_DB_LIST if args[3] == 0 => packet.clone(),
                    READ_DB_LIST => vec![0x96, 0, 0, 5],
                    OPEN_DB => vec![0x97, 1, 0, 0, 0x20, 1, 7],
                    OPEN_INFO => vec![0xab, 1, 0, 0, 0x20, 2, 0, 5],
                    APP | SORT => vec![cmd | 0x80, 0, 0, 5],
                    RECORD => {
                        let i = args[3];
                        let (attr, cat) =
                            [(0x80, 0), (0, 8), (8, 0), (0x10, 15), (0x88, 1)][i as usize];
                        vec![
                            0xa0,
                            1,
                            0,
                            0,
                            0x20,
                            11,
                            0,
                            0,
                            0,
                            i + 1,
                            0,
                            i,
                            0,
                            1,
                            attr,
                            cat,
                            i,
                        ]
                    }
                    CLOSE_DB | END_OF_SYNC => vec![cmd | 0x80, 0, 0, 0],
                    _ => panic!("unexpected command {cmd}"),
                })
            };
            let mut pdb = Vec::new();
            let save = |db: &Database| crate::palm_file::write_database(&mut pdb, db);
            let skip = |_: &[u8], _: &str| panic!("unexpected exclusion");
            if profile {
                palm_desktop_backup(&mut request, save, skip)
            } else {
                retrieve(&mut request, Some(b"DB"), save, skip)
            }
            .unwrap();
            let db = crate::palm_file::read_database(&pdb).unwrap();
            assert_eq!(
                db.items,
                [
                    Item::Record {
                        uid: 2,
                        attributes: 0,
                        category: 8,
                        data: vec![1]
                    },
                    Item::Record {
                        uid: 4,
                        attributes: 0x10,
                        category: 15,
                        data: vec![3]
                    },
                ]
            );
        }
    }

    #[test]
    fn failed_resource_export_ends_sync_only_after_confirmed_close() {
        for (closed, profile) in [(true, false), (false, false), (true, true), (false, true)] {
            let mut db = page(0, false);
            db[13] = if profile { 9 } else { 1 };
            let mut calls = vec![];
            let mut request = |cmd, args: &[u8]| {
                calls.push(cmd);
                Ok(match cmd {
                    READ_SYS_INFO => sysinfo_reply(true),
                    OPEN_CONDUIT => vec![0xae, 0, 0, 0],
                    READ_DB_LIST if args[3] == 0 => db.clone(),
                    READ_DB_LIST => vec![0x96, 0, 0, 5],
                    OPEN_DB => vec![0x97, 1, 0, 0, 0x20, 1, 7],
                    OPEN_INFO => vec![0xab, 1, 0, 0, 0x20, 2, 0, 1],
                    APP | SORT => vec![cmd | 0x80, 0, 0, 5],
                    RESOURCE => {
                        let total = if profile { 2 } else { 0 };
                        vec![
                            0xa3, 1, 0, 0, 0x20, 11, 84, 69, 83, 84, 0, 7, 0, 0, 0, total, 1,
                        ]
                    }
                    CLOSE_DB => vec![0x99, 0, 0, u8::from(!closed)],
                    END_OF_SYNC => {
                        assert_eq!(args, [0, 3]);
                        vec![0xaf, 0, 0, 5]
                    }
                    _ => panic!("unexpected command {cmd}"),
                })
            };
            let save = |_: &Database| -> io::Result<()> { panic!("incomplete database") };
            let skip = |_: &[u8], _: &str| panic!("unexpected exclusion");
            let error = if profile {
                palm_desktop_backup(&mut request, save, skip)
            } else {
                retrieve(&mut request, None, save, skip)
            }
            .unwrap_err();
            assert!(
                error.to_string().contains("incomplete or oversized item"),
                "{error}"
            );
            assert_eq!(
                calls.iter().filter(|&&c| c == END_OF_SYNC).count(),
                usize::from(closed)
            );
            if closed {
                assert!(calls.ends_with(&[CLOSE_DB, END_OF_SYNC]));
            }
        }
    }

    #[test]
    fn validates_chunks_and_empty_items() {
        assert_eq!(encode(RECORD, &[1])[2], 0x21);
        let mut reply = vec![0xa0, 1, 0, 0, 0x20, 10, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        assert!(
            read_part(&mut |_, _| Ok(reply.clone()), 1, RECORD, 0)
                .unwrap()
                .1
                .is_empty()
        );
        assert!(read_part(&mut |_, _| Ok(reply.clone()), 1, RECORD, 1).is_err());
        reply[13] = 1;
        assert!(read_part(&mut |_, _| Ok(reply.clone()), 1, RECORD, 0).is_err());
        let (_, data) = read_part(
            &mut |_, args| {
                let offset = u16_at(args, 2);
                let n = if offset == 0 {
                    16384
                } else {
                    assert_eq!(offset, 16384);
                    1
                };
                let mut r = vec![0x9b, 1, 0, 0, 0xa0, 0];
                r.extend((n + 2u16).to_be_bytes());
                r.extend([0x40, 1]);
                r.resize(10 + usize::from(n), 42);
                Ok(r)
            },
            1,
            APP,
            0,
        )
        .unwrap();
        assert_eq!(data, vec![42; 16385]);
    }

    #[test]
    fn preflight_rejects_collision_without_writes() {
        let mut bytes = [0; 80];
        bytes[..2].copy_from_slice(b"db");
        bytes[60..68].copy_from_slice(b"DATAM5aa");
        let db = crate::palm_file::read_database(&bytes).unwrap();
        let mut calls = vec![];
        let error = preflight(
            &mut |cmd, _| {
                calls.push(cmd);
                Ok(match cmd {
                    READ_SYS_INFO => sysinfo_reply(true),
                    OPEN_CONDUIT => vec![0xae, 0, 0, 0],
                    READ_DB_LIST if calls.len() == 3 => page(0, false),
                    READ_DB_LIST => vec![0x96, 0, 0, 5],
                    _ => panic!("unexpected command"),
                })
            },
            &[db],
        )
        .unwrap_err();
        assert!(error.to_string().contains("already exists"));
    }

    #[test]
    fn write_encodings_and_no_retry_after_uncertain_result() {
        let mut bytes = [0; 80];
        bytes[..2].copy_from_slice(b"M5");
        bytes[60..68].copy_from_slice(b"DATAM5aa");
        let mut db = crate::palm_file::read_database(&bytes).unwrap();
        db.app = vec![1, 2];
        db.sort = vec![3];
        db.items.push(Item::Record {
            uid: 42,
            attributes: 0,
            category: 1,
            data: vec![5; 256],
        });
        let mut steps = [CREATE_DB, WRITE_APP, WRITE_SORT, WRITE_RECORD].into_iter();
        let err = create_and_verify(
            &mut |cmd, arg| {
                assert_eq!(Some(cmd), steps.next());
                match cmd {
                    CREATE_DB => {
                        assert_eq!(arg, b"M5aaDATA\0\0\0\0\0\0M5\0");
                        Ok(vec![0x98, 1, 0, 0, 0x20, 1, 4])
                    }
                    WRITE_APP => {
                        assert_eq!(arg, [4, 0, 0, 2, 1, 2]);
                        Ok(vec![0x9c, 0, 0, 0])
                    }
                    WRITE_SORT => {
                        assert_eq!(arg, [4, 0, 0, 1, 3]);
                        Ok(vec![0x9e, 0, 0, 0])
                    }
                    WRITE_RECORD => {
                        assert_eq!(
                            &encode(cmd, arg)[..14],
                            &[0x21, 1, 0xa0, 0, 1, 8, 4, 0x80, 0, 0, 0, 42, 0, 1]
                        );
                        Err(Error::Transport {
                            command: "WriteRecord",
                            source: io::ErrorKind::TimedOut.into(),
                        })
                    }
                    _ => unreachable!(),
                }
            },
            &SystemInfo {
                rom_version: 0,
                dlp_version: None,
            },
            &db,
        )
        .unwrap_err();
        assert!(matches!(err, Error::Transport { .. }));
        assert!(steps.next().is_none());
    }

    #[test]
    fn out_of_space_closes_handle_and_stops_the_batch() {
        let mut bytes = [0; 80];
        bytes[0] = b'A';
        bytes[33] = 1;
        bytes[60..68].copy_from_slice(b"DATAM5aa");
        let mut first = crate::palm_file::read_database(&bytes).unwrap();
        first.items.push(Item::Resource {
            kind: *b"TEST",
            id: 12,
            data: vec![42],
        });
        bytes[0] = b'B';
        let second = crate::palm_file::read_database(&bytes).unwrap();
        let mut script = [
            (READ_SYS_INFO, sysinfo_reply(true)),
            (OPEN_CONDUIT, vec![0xae, 0, 0, 0]),
            (READ_DB_LIST, vec![0x96, 0, 0, 5]),
            (CREATE_DB, vec![0x98, 1, 0, 0, 0x20, 1, 2]),
            (WRITE_RESOURCE, vec![0xa4, 0, 0, 16]),
            (CLOSE_DB, vec![0x99, 0, 0, 0]),
            (END_OF_SYNC, vec![0xaf, 0, 0, 0]),
        ]
        .into_iter();
        let error = install_batch(
            &mut |cmd, args| {
                let (expected, reply) = script.next().unwrap();
                assert_eq!(cmd, expected);
                match cmd {
                    WRITE_RESOURCE => assert_eq!(args, b"\x02\0TEST\0\x0c\0\x01*"),
                    CLOSE_DB => assert_eq!(args, [2]),
                    END_OF_SYNC => assert_eq!(args, [0, 1]),
                    _ => (),
                }
                Ok(reply)
            },
            &[first, second],
            true,
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("0 verified, A possibly partial, 1 not started")
        );
        assert!(script.next().is_none());
    }

    #[test]
    fn rejects_applications_and_non_test_resources() {
        let mut bytes = [0; 80];
        bytes[0] = b'A';
        bytes[33] = 1;
        bytes[60..68].copy_from_slice(b"applM5aa");
        let mut db = crate::palm_file::read_database(&bytes).unwrap();
        assert!(db.validate_install().is_err());
        db.header.info.database_type = *b"DATA";
        db.items.push(Item::Resource {
            kind: *b"code",
            id: 1,
            data: vec![0],
        });
        assert!(db.validate_install().is_err());
    }
}
