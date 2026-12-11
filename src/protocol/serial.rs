//! Desktop endpoint for Palm OS Direct Serial HotSync.

use std::io::{self, Read};
use std::time::{Duration, Instant};

use serialport::SerialPort;

use super::{
    cmp,
    slp::{Frame, FrameReader},
};

pub(super) const INITIAL_BAUD: u32 = 9600;

/// An established CMP session, holding the serial port until closed or dropped.
pub struct SerialSession {
    _port: Box<dyn SerialPort>,
    baud_rate: u32,
}

impl SerialSession {
    /// Waits for a handheld to initiate an SLP/PADP/CMP handshake at 9600 baud.
    pub fn accept(port: &str, timeout: Duration) -> io::Result<Self> {
        let deadline = Instant::now().checked_add(timeout).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "serial timeout is too large")
        })?;
        remaining(deadline)?;
        let mut link = Link {
            port: serialport::new(port, INITIAL_BAUD).open()?,
            reader: FrameReader::default(),
        };
        let baud_rate = cmp::accept(&mut link, deadline)?;
        link.port.set_baud_rate(baud_rate)?;
        // Give the handheld time to switch its UART before the session is used.
        std::thread::sleep(Duration::from_millis(50));
        Ok(Self {
            _port: link.port,
            baud_rate,
        })
    }

    pub fn baud_rate(&self) -> u32 {
        self.baud_rate
    }

    /// Releases the desktop serial endpoint.
    pub fn close(self) {
        drop(self);
    }
}

pub(super) struct Link {
    port: Box<dyn SerialPort>,
    reader: FrameReader,
}

impl Link {
    pub(super) fn receive(&mut self, deadline: Instant) -> io::Result<Frame> {
        let mut rejected = None;
        loop {
            let result = remaining(deadline).and_then(|_| {
                self.reader.read(SerialRead {
                    port: self.port.as_mut(),
                    deadline,
                })
            });
            match result {
                Ok(frame) if frame.is_hotsync() => return Ok(frame),
                Ok(_) => (),
                Err(error) if error.kind() == io::ErrorKind::InvalidData => rejected = Some(error),
                Err(error) if error.kind() == io::ErrorKind::TimedOut => {
                    return Err(rejected.unwrap_or(error));
                }
                Err(error) => return Err(error),
            }
        }
    }

    pub(super) fn send(&mut self, frame: &Frame, deadline: Instant) -> io::Result<()> {
        let bytes = frame.encode()?;
        let mut pending = bytes.as_slice();
        while !pending.is_empty() {
            self.port.set_timeout(remaining(deadline)?)?;
            match self.port.write(pending) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "serial peer disconnected",
                    ));
                }
                Ok(count) => pending = &pending[count..],
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        self.port.flush()
    }
}

struct SerialRead<'a> {
    port: &'a mut dyn SerialPort,
    deadline: Instant,
}

impl Read for SerialRead<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.port.set_timeout(remaining(self.deadline)?)?;
        self.port.read(bytes)
    }
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|duration| !duration.is_zero())
        .ok_or_else(timeout)
}

fn timeout() -> io::Error {
    io::Error::new(
        io::ErrorKind::TimedOut,
        "timed out waiting for serial HotSync",
    )
}
