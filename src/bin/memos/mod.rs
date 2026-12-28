use std::{
    ffi::OsString,
    fs::File,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
    time::{SystemTime, UNIX_EPOCH},
};

use pilot_link::{
    palm_file::{MAX_FILE_SIZE, read_database},
    protocol::dlp::Item,
};

pub(super) fn run(mut args: impl Iterator<Item = OsString>) -> ExitCode {
    let option = args.next();
    let path = args.next();
    if !matches!(
        option.as_deref().and_then(|s| s.to_str()),
        Some("-f" | "--file")
    ) || args.next().is_some()
    {
        return super::usage_error("memos requires --file or -f and one path");
    }
    let Some(path) = path.filter(|p| !p.is_empty() && !p.as_encoded_bytes().starts_with(b"-"))
    else {
        return super::usage_error("expected a MemoDB path");
    };
    match export(Path::new(&path)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("memos: {error}");
            ExitCode::FAILURE
        }
    }
}

fn export(path: &Path) -> io::Result<()> {
    let meta = path.metadata()?;
    if !meta.is_file() || meta.len() > MAX_FILE_SIZE as u64 {
        return Err(io::Error::other("expected bounded regular file"));
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_FILE_SIZE as u64 + 1)
        .read_to_end(&mut bytes)?;
    let db = read_database(&bytes)?;
    let info = &db.header.info;
    if db.header.flags & 1 != 0
        || info.name != b"MemoDB"
        || info.database_type != *b"DATA"
        || info.creator != *b"memo"
    {
        return Err(io::Error::other(
            "expected a classic MemoDB record database",
        ));
    }

    // CategoryAppInfo has a rename mask, 16 names, 16 IDs and four trailing bytes.
    let mut notes = Vec::new();
    for item in &db.items {
        let Item::Record {
            attributes,
            category,
            data,
            ..
        } = item
        else {
            return Err(io::Error::other("unexpected resource"));
        };
        if attributes & 0x90 != 0 {
            continue;
        }
        if db.app.len() < 278 {
            return Err(io::Error::other("missing or truncated MemoDB AppInfo"));
        }
        let start = 2 + usize::from(*category) * 16;
        let field = &db.app[start..start + 16];
        let end = field
            .iter()
            .position(|&b| b == 0)
            .ok_or_else(|| io::Error::other("unterminated category"))?;
        let body = data
            .strip_suffix(&[0])
            .ok_or_else(|| io::Error::other("unterminated memo"))?;
        notes.push((text(&field[..end], false)?, text(body, true)?));
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?;
    let date = timestamp(now.as_secs());
    let mut out = io::stdout().lock();
    for (category, body) in notes {
        let first = body.split('\n').next().unwrap();
        let suffix = if first.len() >= 40 { "..." } else { "" };
        let title = &first[..first.len().min(40)];
        writeln!(
            out,
            "From Palm.Handheld {date}\n\
            From: pilot-link memos (MemoDB) <Palm.Handheld@your.machine>\n\
            Received: {date}\nTo: You\nDate: {date}\n\
            Subject: [{category}] {title}{suffix}\n\n{body}"
        )?;
    }
    out.flush()
}

fn text(bytes: &[u8], body: bool) -> io::Result<&str> {
    if bytes
        .iter()
        .any(|&b| !((b' '..=b'~').contains(&b) || body && matches!(b, b'\n' | b'\t')))
    {
        return Err(io::Error::other("unsupported MemoDB text"));
    }
    Ok(str::from_utf8(bytes).unwrap())
}

// English ctime layout in UTC, starting on Thursday, 1 January 1970.
fn timestamp(seconds: u64) -> String {
    let mut days = seconds / 86400;
    let weekday = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][(days % 7) as usize];
    let mut year = 1970u64;
    let feb = loop {
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let length = if leap { 366 } else { 365 };
        if days < length {
            break if leap { 29 } else { 28 };
        }
        days -= length;
        year += 1;
    };
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut month = 0;
    for length in [31, feb, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    format!(
        "{weekday} {} {:2} {:02}:{:02}:{:02} {year}",
        months[month],
        days + 1,
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}

#[test]
fn utc_dates() {
    assert_eq!(timestamp(0), "Thu Jan  1 00:00:00 1970");
    assert_eq!(timestamp(951782400), "Tue Feb 29 00:00:00 2000");
    assert_eq!(timestamp(4107542400), "Mon Mar  1 00:00:00 2100");
}
