use std::{
    collections::HashSet,
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

use pilot_link::palm_file::{MAX_FILE_SIZE, read_database, write_database};
use pilot_link::protocol::{
    bluetooth::{Address as BluetoothAddress, BluetoothSession},
    dlp::{Database, Inventory, ReadSession, VfsEntry},
    net::{NetSession, valid_address},
    serial::SerialSession,
    usb::UsbSession,
};

mod file;
mod foto;
mod memos;
mod sync;
const USAGE: &str = "Usage: pilot-link (df | list [-D|--vfsdir <path>] | fetch [-D|--vfsdir <path>] --name <database-or-file> --output <new-dir> | backup --output <new-dir> [--profile palm-desktop] | install --input <file> [--apply] | restore --input <dir> [--apply] | sync --root <dir> --source <id> [--init] [--apply] [--allow-overwrite] [--allow-delete]) --port <serial port | usb: | net:local-IPv4 | bluetooth:device-address> [--timeout-secs <seconds>] [--max-baud <rate>]\n       pilot-link file [--header|-H] [--list|-l] FILE (select at least one view)\n       pilot-link memos (--file|-f) FILE\n       pilot-link foto (--convert|-c) FILE --output NEW.jpg";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

struct Options {
    df: bool,
    sync: Option<sync::Config>,
    input: Option<PathBuf>,
    batch: bool,
    palm_desktop: bool,
    apply: bool,
    output: Option<PathBuf>,
    vfsdir: Option<String>,
    name: Option<String>,
    port: String,
    network: Option<std::net::Ipv4Addr>,
    bluetooth: Option<BluetoothAddress>,
    timeout: Duration,
    max_baud: Option<u32>,
}

fn main() -> ExitCode {
    let mut arguments = env::args().skip(1);
    match arguments.next().as_deref() {
        Some("foto") => foto::run(env::args_os().skip(2)),
        Some("memos") => memos::run(env::args_os().skip(2)),
        Some("file") => file::run(env::args_os().skip(2)),
        Some("--help" | "-h") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(command @ ("df" | "list" | "fetch" | "backup" | "install" | "restore" | "sync")) => {
            match options(command, arguments) {
                Ok(options) => match run(options) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::FAILURE
                    }
                },
                Err(message) => usage_error(message),
            }
        }
        _ => usage_error(
            "expected df, list, fetch, backup, install, restore, sync, file, foto or memos",
        ),
    }
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("{message}\n{USAGE}");
    ExitCode::from(2)
}

fn safe_part(s: &str) -> bool {
    !matches!(s, "" | "." | "..")
        && s.bytes()
            .all(|b| b.is_ascii() && !b.is_ascii_control() && !matches!(b, b'/' | b'\\'))
}

fn options(
    command: &str,
    mut arguments: impl Iterator<Item = String>,
) -> Result<Options, &'static str> {
    let importing = matches!(command, "install" | "restore");
    let mut sync = (command == "sync").then(sync::Config::default);
    let mut apply = false;
    let mut palm_desktop = false;
    let mut input = None;
    let mut output = None;
    let mut vfsdir = None;
    let mut name = None;
    let mut port = None;
    let mut timeout = None;
    let mut max_baud = None;
    while let Some(option) = arguments.next() {
        match option.as_str() {
            "-D" | "--vfsdir" if matches!(command, "list" | "fetch") && vfsdir.is_none() => {
                let path = arguments.next().ok_or("missing VFS path")?;
                if path != "/"
                    && !path
                        .strip_prefix('/')
                        .is_some_and(|p| p.split('/').all(safe_part))
                {
                    return Err("expected / or an absolute ASCII card path");
                }
                vfsdir = Some(path);
            }
            "--profile" if command == "backup" && !palm_desktop => {
                if arguments.next().as_deref() != Some("palm-desktop") {
                    return Err("--profile requires palm-desktop");
                }
                palm_desktop = true;
            }
            "--apply" if (importing || sync.is_some()) && !apply => apply = true,
            "--input" if importing && input.is_none() => {
                input = Some(PathBuf::from(
                    arguments
                        .next()
                        .filter(|v| !v.is_empty() && !v.starts_with('-'))
                        .ok_or("--input requires a path")?,
                ));
            }
            "--output" if matches!(command, "fetch" | "backup") && output.is_none() => {
                output = Some(PathBuf::from(
                    arguments
                        .next()
                        .filter(|v| !v.is_empty() && !v.starts_with('-'))
                        .ok_or("--output requires a new directory")?,
                ));
            }
            "--name" if command == "fetch" && name.is_none() => {
                name = Some(
                    arguments
                        .next()
                        .filter(|v| !v.is_empty() && v.is_ascii() && !v.starts_with("--"))
                        .ok_or("--name requires an exact ASCII name")?,
                );
            }
            "--port" if port.is_none() => {
                port = arguments
                    .next()
                    .filter(|port| !port.is_empty() && !port.starts_with('-'));
                if port.is_none() {
                    return Err(
                        "--port requires a serial port, usb:, net:<local IPv4> or bluetooth:<device address>",
                    );
                }
            }
            "--timeout-secs" if timeout.is_none() => {
                let seconds = arguments
                    .next()
                    .and_then(|value| value.parse::<u64>().ok())
                    .filter(|seconds| *seconds != 0)
                    .ok_or("--timeout-secs requires a positive integer")?;
                timeout = Some(Duration::from_secs(seconds));
            }
            "--max-baud" if max_baud.is_none() => {
                let baud = arguments
                    .next()
                    .and_then(|value| value.parse::<u32>().ok())
                    .filter(|&rate| rate >= 9600)
                    .ok_or("--max-baud requires a rate of at least 9600")?;
                max_baud = Some(baud);
            }
            _ if sync.is_some() => sync.as_mut().unwrap().parse(&option, &mut arguments)?,
            _ => return Err("unexpected or repeated option"),
        }
    }
    if importing && input.is_none() {
        return Err("--input is required");
    }
    if matches!(command, "fetch" | "backup") && output.is_none() {
        return Err("--output is required");
    }
    if command == "fetch" && name.is_none() {
        return Err("--name is required");
    }
    if let Some(file) = &name {
        if let Some(path) = &vfsdir {
            if path == "/"
                || !safe_part(file)
                || file.len() > 255
                || file.ends_with([' ', '.'])
                || file.contains([':', '*', '?', '"', '<', '>', '|'])
                || file.eq_ignore_ascii_case(MARKER)
                || reserved(file.split('.').next().unwrap())
            {
                return Err("expected a card directory and a safe single filename");
            }
        } else if file.len() > 31 {
            return Err("database name exceeds 31 bytes");
        }
    }
    if let Some(cfg) = &sync {
        cfg.validate(apply)?;
    }
    let port = port.ok_or("--port is required")?;
    if palm_desktop && port != "usb:" {
        return Err("--profile palm-desktop requires --port usb:");
    }
    if port.starts_with("usb:") && port != "usb:" {
        return Err("use --port usb: without a device suffix");
    }
    if (port == "usb:" || port.starts_with("net:"))
        && (!matches!(command, "df" | "list" | "fetch" | "backup") || max_baud.is_some())
    {
        return Err("usb: and net: support only df, list, fetch and backup without --max-baud");
    }
    let network = if let Some(host) = port.strip_prefix("net:") {
        Some(
            host.parse()
                .ok()
                .filter(|ip| valid_address(*ip))
                .ok_or("net: requires a local unicast IPv4 address")?,
        )
    } else {
        None
    };
    let bluetooth = port
        .strip_prefix("bluetooth:")
        .or_else(|| port.strip_prefix("bt:"));
    let bluetooth = match bluetooth {
        Some(address) => {
            if !matches!(command, "list" | "fetch") || max_baud.is_some() {
                return Err("bluetooth: supports only list and fetch without --max-baud");
            }
            Some(address.parse()?)
        }
        None => None,
    };
    if bluetooth.is_some() && vfsdir.is_some() {
        return Err("VFS requires serial, NET or USB");
    }
    Ok(Options {
        df: command == "df",
        vfsdir,
        sync,
        input,
        apply,
        batch: command == "restore",
        palm_desktop,
        output,
        name,
        port,
        network,
        bluetooth,
        timeout: timeout.unwrap_or(DEFAULT_TIMEOUT),
        max_baud,
    })
}

fn run(
    Options {
        df,
        vfsdir,
        sync,
        input,
        apply,
        batch,
        palm_desktop,
        output,
        name,
        port,
        network,
        bluetooth,
        timeout,
        max_baud,
    }: Options,
) -> Result<(), String> {
    let directory = output
        .as_deref()
        .map(new_directory)
        .transpose()
        .map_err(|e| format!("Cannot create backup directory: {e}"))?;
    let connect = || {
        eprintln!("Waiting for Direct Serial HotSync on {port}");
        match max_baud {
            Some(rate) => SerialSession::accept_with_max_baud(&port, timeout, rate),
            None => SerialSession::accept(&port, timeout),
        }
        .map_err(|error| format!("Serial handshake on {port}: {error}"))
    };
    if let Some(cfg) = sync {
        return cfg.run(apply, timeout, connect).map_err(|e| e.to_string());
    }
    if let Some(path) = input {
        let databases = inputs(&path, batch).map_err(|e| format!("Input rejected: {e}"))?;
        for db in &databases {
            println!(
                "Plan {} ({} items)",
                display_bytes(&db.header.info.name),
                db.items.len()
            );
        }
        let session = connect()?;
        if apply {
            session
                .install(timeout, &databases)
                .map_err(|e| e.to_string())?;
            println!("HotSync complete. {} verified.", databases.len());
        } else {
            session
                .preflight(timeout, &databases)
                .map_err(|e| e.to_string())?;
            println!("Preflight complete. No writes.");
        }
        return Ok(());
    }
    let read_session = || match network {
        None if port == "usb:" => {
            eprintln!("Waiting for USB HotSync; connect one handheld and press HotSync");
            UsbSession::accept(timeout)
                .map(ReadSession::Usb)
                .map_err(|e| format!("USB HotSync setup: {e}"))
        }
        None => connect().map(ReadSession::Serial),
        Some(address) => {
            eprintln!("Waiting for Network HotSync on {address}:14238");
            let session = NetSession::accept(address, timeout)
                .map_err(|e| format!("NetSync handshake on {address}: {e}"))?;
            let peer = session
                .peer_addr()
                .map_err(|e| format!("NetSync peer: {e}"))?;
            eprintln!("NetSync connected to {peer}");
            Ok(ReadSession::Network(session))
        }
    };
    if df {
        let cards = read_session()?
            .storage_info(timeout)
            .map_err(|e| e.to_string())?;
        let mut out = io::stdout().lock();
        for card in cards {
            let ram = u64::from(card.ram);
            let used = ram - u64::from(card.free);
            let percent = (used * 100)
                .checked_div(ram)
                .map_or_else(|| "N/A".to_owned(), |n| format!("{n}%"));
            let rom = u64::from(card.rom);
            writeln!(out, "Card {} (bytes)\nROM: {rom}\nRAM: {ram} total, {used} used ({percent}), {} free\nROM + RAM: {} total, {} used",
                card.card, card.free, rom + ram, rom + used).map_err(|e| e.to_string())?;
        }
        return out.flush().map_err(|e| e.to_string());
    }
    let connect_bluetooth = |address| {
        eprintln!("Waiting for HotSync from the paired Bluetooth device");
        BluetoothSession::accept(address, timeout)
            .map_err(|error| format!("Bluetooth HotSync: {error}"))
    };
    if let Some(path) = vfsdir {
        if let (Some(dir), Some(name)) = (&directory, &name) {
            verify_directory(dir).map_err(|e| e.to_string())?;
            let mut out = File::create_new(dir.join(name)).map_err(|e| e.to_string())?;
            read_session()?
                .fetch_vfs(timeout, &path, name, &mut out)
                .and_then(|()| out.sync_all())
                .map_err(|e| format!("{path}/{name}: {e}"))?;
            drop(out);
            complete(dir, Ok(()))?;
            println!("Saved {name}");
            return Ok(());
        }
        let entries = read_session()?
            .list_vfs(timeout, &path)
            .map_err(|e| format!("{path}: {e}"))?;
        if entries.is_empty() {
            println!(
                "{}",
                if path == "/" {
                    "No volumes"
                } else {
                    "Empty directory"
                }
            )
        }
        for entry in entries {
            match entry {
                VfsEntry::Volume(name) => println!("Volume /{name}"),
                VfsEntry::Directory(name) => println!("Directory {name}"),
                VfsEntry::File(name) => println!("File {name}"),
            }
        }
        return Ok(());
    }
    if let Some(dir) = directory {
        let mut saved = 0;
        let mut skipped = 0;
        let mut used = HashSet::new();
        let result = (|| {
            let save = |db: &Database| {
                let file = filename(&db.header.info.name, db.header.flags & 1 != 0)?;
                if !used.insert(file.to_ascii_lowercase()) {
                    return Err(io::Error::other("filename collision"));
                }
                verify_directory(&dir)?;
                let mut out = File::create_new(dir.join(&file))?;
                write_database(&mut out, db)?;
                out.sync_all()?;
                saved += 1;
                println!("Saved {file}");
                Ok(())
            };
            let skip = |name: &[u8], reason: &str| {
                skipped += 1;
                println!("Skipped {}: {reason}", display_bytes(name));
            };
            if let Some(address) = bluetooth {
                let name = name
                    .as_deref()
                    .ok_or("Bluetooth fetch requires an exact database name")?;
                connect_bluetooth(address)?.fetch(timeout, name.as_bytes(), save, skip)
            } else if palm_desktop {
                let session = read_session()?;
                session.backup_palm_desktop(timeout, save, skip)
            } else {
                let session = read_session()?;
                session.retrieve(timeout, name.as_deref().map(str::as_bytes), save, skip)
            }
            .map_err(|e| e.to_string())
        })();
        complete(&dir, result).map_err(|e| {
            format!(
                "Incomplete backup in {}: {e} ({saved} saved, {skipped} skipped, 1 failure)",
                dir.display()
            )
        })?;
        println!("HotSync complete. {saved} saved, {skipped} skipped, 0 failures.");
        return Ok(());
    }
    let inventory = match bluetooth {
        Some(address) => connect_bluetooth(address)?.list_ram_databases(timeout),
        None => read_session()?.list_ram_databases(timeout),
    }
    .map_err(|error| error.to_string())?;
    write_inventory(io::stdout().lock(), &inventory)
        .map_err(|error| format!("Writing inventory: {error}"))
}

fn inputs(path: &Path, batch: bool) -> io::Result<Vec<Database>> {
    if path
        .components()
        .any(|c| c == std::path::Component::ParentDir)
    {
        return Err(io::Error::other("parent traversal in input"));
    }
    let path = std::path::absolute(path)?;
    let parent = if batch {
        path.as_path()
    } else {
        path.parent()
            .ok_or_else(|| io::Error::other("expected file"))?
    };
    verify_directory(parent)?;
    match parent.join(MARKER).symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e),
        Ok(_) => return Err(io::Error::other("incomplete backup")),
    }
    let mut files = if batch {
        fs::read_dir(parent)?
            .map(|e| e.map(|v| v.path()))
            .collect::<io::Result<Vec<_>>>()?
    } else {
        vec![path]
    };
    files.sort();
    let mut databases = vec![];
    let mut names = HashSet::new();
    for file in files {
        let meta = file.symlink_metadata()?;
        reject_link(&meta)?;
        let resource = match file.extension().and_then(|s| s.to_str()) {
            Some(s) if s.eq_ignore_ascii_case("prc") => true,
            Some(s) if s.eq_ignore_ascii_case("pdb") => false,
            _ if batch => continue,
            _ => return Err(io::Error::other("expected PDB or PRC")),
        };
        if !meta.is_file() || meta.len() > MAX_FILE_SIZE as u64 {
            return Err(io::Error::other("expected bounded regular file"));
        }
        let mut bytes = Vec::new();
        File::open(&file)?
            .take(MAX_FILE_SIZE as u64 + 1)
            .read_to_end(&mut bytes)?;
        let db = read_database(&bytes)
            .map_err(|e| io::Error::other(format!("{}: {e}", file.display())))?;
        if (db.header.flags & 1 != 0) != resource {
            return Err(io::Error::other(
                "file extension disagrees with database flags",
            ));
        }
        if !names.insert(db.header.info.name.to_ascii_lowercase()) {
            return Err(io::Error::other("duplicate input database name"));
        }
        db.validate_install()?;
        databases.push(db);
    }
    if databases.is_empty() {
        return Err(io::Error::other("no databases to install"));
    }
    Ok(databases)
}

fn write_inventory(mut output: impl Write, inventory: &Inventory) -> io::Result<()> {
    writeln!(
        output,
        "ROM version: 0x{:08x}",
        inventory.system.rom_version
    )?;
    if let Some((major, minor)) = inventory.system.dlp_version {
        writeln!(output, "DLP version: {major}.{minor}")?;
    }
    writeln!(output, "Name\tType\tCreator")?;
    for database in &inventory.databases {
        writeln!(
            output,
            "{}\t{}\t{}",
            display_bytes(&database.name),
            display_bytes(&database.database_type),
            display_bytes(&database.creator)
        )?;
    }
    writeln!(
        output,
        "HotSync complete. {} RAM databases.",
        inventory.databases.len()
    )?;
    output.flush()
}

fn display_bytes(bytes: &[u8]) -> String {
    let mut value = String::new();
    for &byte in bytes {
        match byte {
            b'\\' => value.push_str("\\\\"),
            b' '..=b'~' => value.push(char::from(byte)),
            _ => {
                use std::fmt::Write;
                write!(value, "\\x{byte:02x}").unwrap();
            }
        }
    }
    value
}

const MARKER: &str = ".incomplete";

fn reject_link(meta: &fs::Metadata) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("reparse point in path"));
        }
    }
    if meta.is_symlink() {
        return Err(io::Error::other("symlink in path"));
    }
    Ok(())
}

fn verify_directory(path: &Path) -> io::Result<()> {
    for ancestor in path.ancestors() {
        let meta = ancestor.symlink_metadata()?;
        reject_link(&meta)?;
        if !meta.is_dir() {
            return Err(io::Error::other("expected a directory without links"));
        }
    }
    Ok(())
}

fn output_parent(path: &Path) -> io::Result<PathBuf> {
    std::path::absolute(
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )
}

fn new_directory(path: &Path) -> io::Result<PathBuf> {
    let leaf = path
        .file_name()
        .ok_or_else(|| io::Error::other("invalid directory name"))?;
    let parent = output_parent(path)?;
    verify_directory(&parent)?;
    let dir = parent.canonicalize()?.join(leaf);
    let builder = &mut fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir)?;
    verify_directory(&dir)?;
    File::create_new(dir.join(MARKER))?.sync_all()?;
    Ok(dir)
}

fn complete(dir: &Path, result: Result<(), String>) -> Result<(), String> {
    result?;
    verify_directory(dir)
        .and_then(|_| fs::remove_file(dir.join(MARKER)))
        .map_err(|e| e.to_string())
}

fn reserved(base: &str) -> bool {
    let key = base.trim().to_ascii_uppercase();
    key.is_empty()
        || matches!(
            key.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        || (key.len() == 4
            && (key.starts_with("COM") || key.starts_with("LPT"))
            && key.as_bytes()[3].is_ascii_digit())
}

fn filename(name: &[u8], resource: bool) -> io::Result<String> {
    let mut base = String::new();
    for &b in name {
        if b.is_ascii_alphanumeric() || matches!(b, b' ' | b'-' | b'_') {
            base.push(b as char)
        } else {
            base.push_str(&format!("%{b:02X}"))
        }
    }
    if reserved(&base) {
        return Err(io::Error::other("reserved filename"));
    }
    base.push_str(if resource { ".prc" } else { ".pdb" });
    Ok(base)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vfs_fetch_names() {
        for name in [
            "..",
            "a/b",
            "a\\b",
            "NUL.txt",
            "COM1.x",
            "a:b",
            "a.",
            "a ",
            ".INCOMPLETE",
            "bad*",
        ] {
            assert!(
                options(
                    "fetch",
                    [
                        "-D", "/card1", "--name", name, "--port", "usb:", "--output", "x"
                    ]
                    .map(String::from)
                    .into_iter()
                )
                .is_err()
            );
        }
        let args = [
            "--name",
            "12345678901234567890123456789012",
            "--port",
            "usb:",
            "--output",
            "x",
        ];
        assert!(options("fetch", args.map(String::from).into_iter()).is_err());
        assert!(
            options(
                "fetch",
                args.into_iter().chain(["-D", "/card1"]).map(String::from)
            )
            .is_ok()
        );
    }
    #[test]
    fn vfs_list_paths() {
        for path in ["/", "/SmallCard", "/SmallCard/PALM"] {
            assert!(
                options(
                    "list",
                    ["--port", "usb:", "-D", path].map(String::from).into_iter()
                )
                .is_ok()
            );
        }
        for path in ["", "a", "/a/..", "/a//b", "/a/\\b", "/卡"] {
            assert!(
                options(
                    "list",
                    ["--port", "usb:", "--vfsdir", path]
                        .map(String::from)
                        .into_iter()
                )
                .is_err()
            );
        }
    }
    #[test]
    fn preserves_previous_backup_and_marks_failures() {
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "pilot-m4-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let dir = new_directory(&dir).unwrap();
        for error in ["write failed", "EndOfSync failed"] {
            assert!(complete(&dir, Err(error.into())).is_err());
            assert!(dir.join(MARKER).exists());
        }
        complete(&dir, Ok(())).unwrap();
        assert!(new_directory(&dir).is_err());
        assert!(!dir.join(MARKER).exists());
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn relative_directory_uses_current_parent() {
        assert_eq!(
            output_parent(Path::new("backup")).unwrap(),
            std::env::current_dir().unwrap()
        );
    }
    #[test]
    fn encodes_untrusted_names() {
        assert_eq!(
            filename(b"../x\\%\xff", false).unwrap(),
            "%2E%2E%2Fx%5C%25%FF.pdb"
        );
        assert!(filename(b"cOm1", true).is_err());
        assert!(filename(b"NUL ", true).is_err());
    }

    #[test]
    fn bluetooth_port_is_limited_to_list_and_fetch() {
        let bluetooth = "bluetooth:00:11:22:33:44:55";
        let bt = "bt:00:11:22:33:44:55";
        let parse =
            |command, args: &str| options(command, args.split_whitespace().map(str::to_owned));
        for port in [bluetooth, bt] {
            assert!(
                parse("list", &format!("--port {port}"))
                    .unwrap()
                    .bluetooth
                    .is_some()
            );
            assert!(
                parse(
                    "fetch",
                    &format!("--name TestDB --output dest --port {port}")
                )
                .is_ok()
            );
            assert!(parse("backup", &format!("--output dest --port {port}")).is_err());
            assert!(parse("install", &format!("--input data --port {port}")).is_err());
            assert!(parse("restore", &format!("--input dir --port {port}")).is_err());
            assert!(parse("sync", &format!("--root dest --source src --port {port}")).is_err());
            assert!(parse("list", &format!("--port {port} --max-baud 9600")).is_err());
        }
        for address in [
            "",
            "00:11:22:33:44",
            "00:11:22:33:44:GG",
            "+1:11:22:33:44:55",
            "00:00:00:00:00:00",
            "FF:FF:FF:FF:FF:FF",
        ] {
            assert!(parse("list", &format!("--port bluetooth:{address}")).is_err());
        }
    }

    #[test]
    fn usb_accepts_only_read_commands_and_no_serial_options() {
        let parse = |s: &str| {
            let mut args = s.split_whitespace();
            options(args.next().unwrap(), args.map(str::to_owned))
        };
        for line in [
            "list --port usb:",
            "fetch --name MemoDB --output dest --port usb:",
            "backup --port usb: --output dest --timeout-secs 1",
        ] {
            assert_eq!(parse(line).unwrap().port, "usb:");
        }
        assert!(
            !parse("backup --port usb: --output dest")
                .unwrap()
                .palm_desktop
        );
        assert!(
            parse("backup --profile palm-desktop --port usb: --output dest")
                .unwrap()
                .palm_desktop
        );
        for line in [
            "backup --profile palm-desktop --port COM7 --output dest",
            "backup --profile palm-desktop --port net:127.0.0.1 --output dest",
            "list --port usb: --profile palm-desktop",
            "fetch --name DB --output dest --port usb: --profile palm-desktop",
            "backup --output dest --port usb: --profile",
            "backup --output dest --port usb: --profile other",
            "backup --output dest --port usb: --profile palm-desktop --profile palm-desktop",
            "list --port usb:any",
            "list --port usb: --max-baud 9600",
            "install --input file --port usb:",
            "restore --input dir --port usb: --apply",
            "sync --root dir --source test --port usb:",
            "backup --output dest --port usb: --apply",
        ] {
            assert!(parse(line).is_err(), "{line}");
        }
    }

    #[test]
    fn network_requires_explicit_address_and_read_only_command() {
        let parse = |s: &str| {
            let mut args = s.split_whitespace();
            options(args.next().unwrap(), args.map(str::to_owned))
        };
        for line in [
            "list --port net:",
            "list --port net:0.0.0.0",
            "list --port net:255.255.255.255",
            "list --port net:224.0.0.1",
            "list --port net:localhost",
            "list --port net:127.0.0.1 --max-baud 9600",
            "install --input file --port net:127.0.0.1",
            "restore --input dir --port net:127.0.0.1 --apply",
            "sync --root dir --source test --port net:127.0.0.1",
        ] {
            assert!(parse(line).is_err(), "{line}");
        }
        assert_eq!(
            parse("list --port net:127.0.0.1").unwrap().network,
            Some(std::net::Ipv4Addr::LOCALHOST)
        );
        assert!(parse("list --port COM13").unwrap().network.is_none());
    }

    #[test]
    fn apply_is_explicit_and_only_for_imports() {
        let args = |s: &str| {
            s.split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>()
                .into_iter()
        };
        assert!(
            !options("install", args("--port COM13 --input sample.pdb"))
                .unwrap()
                .apply
        );
        assert!(
            options("restore", args("--apply --port COM13 --input samples"))
                .unwrap()
                .apply
        );
        assert!(
            options(
                "restore",
                args("--apply --apply --port COM13 --input samples")
            )
            .is_err()
        );
        assert!(options("list", args("--port COM13 --apply")).is_err());
        assert!(options("install", args("--port COM13 --apply")).is_err());
    }

    #[test]
    fn validates_all_inputs_before_connecting() {
        let dir = env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("pilot-m5-{}", std::process::id()));
        let dir = new_directory(&dir).unwrap();
        let mut bytes = [0; 80];
        bytes[..3].copy_from_slice(b"A/B");
        bytes[60..68].copy_from_slice(b"DATAM5aa");
        let file = dir.join("A%2FB.pdb");
        fs::write(&file, bytes).unwrap();
        assert!(inputs(&file, false).is_err());
        complete(&dir, Ok(())).unwrap();
        let frozen = inputs(&dir, true).unwrap();
        assert_eq!(frozen[0].header.info.name, b"A/B");
        let last = dir.join("z.pdb");
        fs::write(&last, bytes).unwrap();
        assert!(inputs(&dir, true).is_err());
        fs::write(&last, []).unwrap();
        assert!(inputs(&dir, true).is_err());
        fs::remove_file(last).unwrap();
        #[cfg(unix)]
        {
            let link = dir.join("link.pdb");
            std::os::unix::fs::symlink(&file, &link).unwrap();
            assert!(inputs(&link, false).is_err());
            assert!(inputs(&dir, true).is_err());
            fs::remove_file(link).unwrap();
        }
        fs::remove_file(file).unwrap();
        assert!(inputs(&dir, true).is_err());
        fs::remove_dir(dir).unwrap();
    }
}
