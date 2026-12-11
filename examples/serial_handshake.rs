use std::{env, error::Error, process::ExitCode, time::Duration};

use pilot_link::protocol::serial::SerialSession;

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let port = args
        .next()
        .ok_or("usage: serial_handshake PORT [TIMEOUT_SECONDS]")?;
    let timeout: u64 = args.next().as_deref().unwrap_or("30").parse()?;
    if args.next().is_some() || timeout == 0 {
        return Err("usage: serial_handshake PORT [TIMEOUT_SECONDS]".into());
    }
    println!("Waiting for Direct Serial HotSync on {port}");
    let session = SerialSession::accept(&port, Duration::from_secs(timeout))?;
    println!("CMP handshake complete at {} baud", session.baud_rate());
    session.close();
    println!("Serial port closed");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
