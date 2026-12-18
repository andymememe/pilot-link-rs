//! Desktop endpoint for Palm OS Direct Serial HotSync.

use std::io::{self, Read};
use std::time::{Duration, Instant};

use serialport::SerialPort;

use super::{
    cmp,
    slp::{Frame, FrameReader},
};

pub(super) const INITIAL_BAUD: u32 = 9600;
const DEFAULT_MAX_BAUD: u32 = 115200;

/// An established CMP session, holding the serial port until closed or dropped.
pub struct SerialSession {
    pub(super) link: Link,
    baud_rate: u32,
}

impl SerialSession {
    /// Waits for a handheld to initiate an SLP/PADP/CMP handshake at 9600 baud.
    pub fn accept(port: &str, timeout: Duration) -> io::Result<Self> {
        Self::accept_with_max_baud(port, timeout, DEFAULT_MAX_BAUD)
    }

    /// Accepts HotSync and negotiates the highest supported rate within both endpoints' limits.
    pub fn accept_with_max_baud(port: &str, timeout: Duration, max_baud: u32) -> io::Result<Self> {
        if max_baud < INITIAL_BAUD {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "maximum baud must be at least 9600",
            ));
        }
        let deadline = deadline_after(timeout)?;
        let mut link = Link {
            port: Port::Serial(serialport::new(port, INITIAL_BAUD).open()?),
            reader: FrameReader::default(),
        };
        let baud_rate = cmp::accept(&mut link, max_baud, deadline)?;
        if let Port::Serial(port) = &mut link.port {
            port.set_baud_rate(baud_rate)?;
        }
        // Give the handheld time to switch its UART before the session is used.
        std::thread::sleep(Duration::from_millis(50));
        Ok(Self { link, baud_rate })
    }

    pub fn baud_rate(&self) -> u32 {
        self.baud_rate
    }

    /// Releases the desktop serial endpoint.
    pub fn close(self) {
        drop(self);
    }
}

enum Port {
    Serial(Box<dyn SerialPort>),
    Usb(super::usb::Pipe),
    Bluetooth(super::bluetooth::Stream),
}

pub(super) struct Link {
    port: Port,
    reader: FrameReader,
}

impl Link {
    pub(super) fn bluetooth(stream: super::bluetooth::Stream) -> Self {
        Self {
            port: Port::Bluetooth(stream),
            reader: FrameReader::default(),
        }
    }

    pub(super) fn is_bluetooth(&self) -> bool {
        matches!(self.port, Port::Bluetooth(_))
    }

    pub(super) fn usb(pipe: super::usb::Pipe) -> Self {
        Self {
            port: Port::Usb(pipe),
            reader: FrameReader::default(),
        }
    }

    pub(super) fn receive(&mut self, deadline: Instant) -> io::Result<Frame> {
        let mut rejected = None;
        loop {
            let result = remaining(deadline).and_then(|_| {
                self.reader.read(TimedRead {
                    port: &mut self.port,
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
        let port = match &mut self.port {
            Port::Usb(pipe) => return pipe.send(&bytes, deadline),
            Port::Bluetooth(stream) => return stream.send(&bytes, deadline),
            Port::Serial(port) => port,
        };
        let mut pending = bytes.as_slice();
        while !pending.is_empty() {
            port.set_timeout(remaining(deadline)?)?;
            match port.write(pending) {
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
        port.flush()
    }
}

struct TimedRead<'a> {
    port: &'a mut Port,
    deadline: Instant,
}

impl Read for TimedRead<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        match &mut self.port {
            Port::Usb(pipe) => pipe.read(bytes, self.deadline),
            Port::Bluetooth(stream) => stream.read(bytes, self.deadline),
            Port::Serial(port) => {
                port.set_timeout(remaining(self.deadline)?)?;
                port.read(bytes)
            }
        }
    }
}

pub(super) fn deadline_after(timeout: Duration) -> io::Result<Instant> {
    let deadline = Instant::now().checked_add(timeout).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "HotSync timeout is too large")
    })?;
    remaining(deadline)?;
    Ok(deadline)
}

pub(super) fn remaining(deadline: Instant) -> io::Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|duration| !duration.is_zero())
        .ok_or_else(timeout)
}

fn timeout() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "timed out waiting for HotSync")
}
