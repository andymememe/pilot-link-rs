use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};

use pilot_link::{
    palm_file::{MAX_FILE_SIZE, read_database},
    protocol::dlp::Item,
};

pub(super) fn run(args: impl Iterator<Item = OsString>) -> ExitCode {
    let args = args.collect::<Vec<_>>();
    let [mode, input, option, output] = args.as_slice() else {
        return super::usage_error("foto requires --convert FILE --output NEW.jpg");
    };
    if !matches!(mode.to_str(), Some("--convert" | "-c"))
        || option != "--output"
        || [input, output]
            .iter()
            .any(|p| p.is_empty() || p.as_encoded_bytes().starts_with(b"-"))
    {
        return super::usage_error("invalid foto arguments");
    }
    match convert(Path::new(input), Path::new(output)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("foto: {error}");
            ExitCode::FAILURE
        }
    }
}

fn convert(input: &Path, output: &Path) -> io::Result<()> {
    let meta = input.metadata()?;
    if !meta.is_file() || meta.len() > MAX_FILE_SIZE as u64 {
        return Err(io::Error::other("expected bounded regular file"));
    }
    let mut bytes = Vec::new();
    File::open(input)?
        .take(MAX_FILE_SIZE as u64 + 1)
        .read_to_end(&mut bytes)?;
    let db = read_database(&bytes)?;
    drop(bytes);
    let info = &db.header.info;
    if db.header.flags & 1 != 0 || info.database_type != *b"Foto" || info.creator != *b"Foto" {
        return Err(io::Error::other("expected a Foto/Foto record database"));
    }

    let mut jpeg = Vec::new();
    let mut previous_len = 0;
    for (i, item) in db.items.iter().enumerate() {
        let Item::Record { data, .. } = item else {
            return Err(io::Error::other("unexpected resource"));
        };
        let Some((header, payload)) = data.split_at_checked(8) else {
            return Err(io::Error::other("truncated DBLK header"));
        };
        if &header[..6] != b"DBLK\0\0"
            || usize::from(u16::from_be_bytes([header[6], header[7]])) != payload.len()
            || payload.len() > 4096
            || (payload.is_empty() && (previous_len != 4096 || i + 1 != db.items.len()))
        {
            return Err(io::Error::other(format!("invalid DBLK at index {i}")));
        }
        jpeg.extend_from_slice(payload);
        previous_len = payload.len();
    }
    if !jpeg.starts_with(&[0xff, 0xd8]) || !jpeg.ends_with(&[0xff, 0xd9]) {
        return Err(io::Error::other("missing JPEG start or end marker"));
    }

    let mut file = File::create_new(output)?;
    if let Err(error) = file.write_all(&jpeg).and_then(|_| file.sync_all()) {
        drop(file);
        if let Err(cleanup) = fs::remove_file(output) {
            eprintln!("could not remove {}: {cleanup}", output.display());
        }
        return Err(error);
    }
    Ok(())
}
