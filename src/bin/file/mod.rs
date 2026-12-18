use std::{
    ffi::OsString,
    fs::File,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};

use pilot_link::{
    palm_file::{MAX_FILE_SIZE, read_database},
    protocol::dlp::Item,
};

pub(super) fn run(args: impl Iterator<Item = OsString>) -> ExitCode {
    let (mut header, mut list, mut path) = (false, false, None);
    for arg in args {
        match arg.to_str() {
            Some("-H" | "--header") => header = true,
            Some("-l" | "--list") => list = true,
            _ if arg.as_encoded_bytes().starts_with(b"-") || arg.is_empty() => {
                return super::usage_error("invalid file option or path");
            }
            _ if path.is_none() => path = Some(arg),
            _ => return super::usage_error("expected a single file"),
        }
    }
    let Some(path) = path.filter(|_| header || list) else {
        return super::usage_error("file requires a view and one path");
    };
    let path = Path::new(&path);
    match inspect(path, header, list) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}

fn inspect(path: &Path, header: bool, list: bool) -> io::Result<()> {
    let meta = path.metadata()?;
    if !meta.is_file() || meta.len() > MAX_FILE_SIZE as u64 {
        return Err(io::Error::other("expected bounded regular file"));
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_FILE_SIZE as u64 + 1)
        .read_to_end(&mut bytes)?;
    let db = read_database(&bytes)?;
    let h = &db.header;
    let mut out = io::stdout().lock();
    if header {
        writeln!(out, "name\t{}", super::display_bytes(&h.info.name))?;
        writeln!(out, "flags\t{:#x}", h.flags)?;
        writeln!(out, "version\t{}", h.version)?;
        writeln!(out, "modification\t{}", h.modification)?;
        writeln!(out, "type\t{}", super::display_bytes(&h.info.database_type))?;
        writeln!(out, "creator\t{}", super::display_bytes(&h.info.creator))?;
    }
    if list {
        writeln!(out, "entries\t{}", db.items.len())?;
        if h.flags & 1 == 0 {
            writeln!(out, "index\tsize\tattrs\tcat\tuid")?;
        } else {
            writeln!(out, "index\tsize\ttype\tid")?;
        }
        for (index, item) in db.items.iter().enumerate() {
            match item {
                Item::Record {
                    uid,
                    attributes,
                    category,
                    data,
                } => writeln!(
                    out,
                    "{index}\t{}\t{attributes:#x}\t{category}\t{uid:#x}",
                    data.len()
                )?,
                Item::Resource { kind, id, data } => writeln!(
                    out,
                    "{index}\t{}\t{}\t{id}",
                    data.len(),
                    super::display_bytes(kind)
                )?,
            }
        }
    }
    out.flush()
}
