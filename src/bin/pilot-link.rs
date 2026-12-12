use std::{
    env,
    io::{self, Write},
    process::ExitCode,
    time::Duration,
};

use pilot_link::protocol::{dlp::Inventory, serial::SerialSession};

const USAGE: &str =
    "Usage: pilot-link list --port <serial port> [--timeout-secs <seconds>] [--max-baud <rate>]";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

struct Options {
    port: String,
    timeout: Duration,
    max_baud: Option<u32>,
}

fn main() -> ExitCode {
    let mut arguments = env::args().skip(1);
    match arguments.next().as_deref() {
        Some("--help" | "-h") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("list") => match options(arguments) {
            Ok(options) => match list(options) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
            },
            Err(message) => usage_error(message),
        },
        _ => usage_error("expected the list command"),
    }
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("{message}\n{USAGE}");
    ExitCode::from(2)
}

fn options(mut arguments: impl Iterator<Item = String>) -> Result<Options, &'static str> {
    let mut port = None;
    let mut timeout = None;
    let mut max_baud = None;
    while let Some(option) = arguments.next() {
        match option.as_str() {
            "--port" if port.is_none() => {
                port = arguments
                    .next()
                    .filter(|port| !port.is_empty() && !port.starts_with('-'));
                if port.is_none() {
                    return Err("--port requires a serial port");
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
            _ => return Err("unexpected or repeated option"),
        }
    }
    Ok(Options {
        port: port.ok_or("--port is required")?,
        timeout: timeout.unwrap_or(DEFAULT_TIMEOUT),
        max_baud,
    })
}

fn list(
    Options {
        port,
        timeout,
        max_baud,
    }: Options,
) -> Result<(), String> {
    eprintln!("Waiting for Direct Serial HotSync on {port}");
    let session = match max_baud {
        Some(rate) => SerialSession::accept_with_max_baud(&port, timeout, rate),
        None => SerialSession::accept(&port, timeout),
    }
    .map_err(|error| format!("Serial handshake on {port}: {error}"))?;
    let inventory = session
        .list_ram_databases(timeout)
        .map_err(|error| error.to_string())?;
    write_inventory(io::stdout().lock(), &inventory)
        .map_err(|error| format!("Writing inventory: {error}"))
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
