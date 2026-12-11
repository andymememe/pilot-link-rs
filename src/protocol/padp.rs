//! PADP: Packet Assembly/Disassembly Protocol
//!
//! The Packet Assembly/Disassembly Protocol (PADP) sends and receives buffered data.
//! PADP is an efficient protocol featuring variable-size block transfers with robust error checking and automatic retries.
//! Applications don't need access to this part of the system.

use std::{
    io,
    time::{Duration, Instant},
};

use super::{serial::Link, slp::Frame};

const DATA: u8 = 1;
const ACK: u8 = 2;
const FIRST: u8 = 0x80;
const LAST: u8 = 0x40;
const LONG_SIZE: u8 = 0x10;
const HANDSHAKE_TRANSACTION: u8 = 0xff;
const ACK_WAIT: Duration = Duration::from_secs(2);
const SEND_ATTEMPTS: usize = 3;

pub(super) fn receive_command<const SIZE: usize>(
    link: &mut Link,
    deadline: Instant,
) -> io::Result<([u8; SIZE], Frame)> {
    let mut command = Command::<SIZE>::default();
    let mut last_fragment = None;
    loop {
        let frame = link.receive(deadline)?;
        if frame.transaction != HANDSHAKE_TRANSACTION || frame.payload.first() != Some(&DATA) {
            continue;
        }
        let packet = Packet::parse(&frame.payload)?;
        if last_fragment.as_ref() == Some(&frame) {
            acknowledge(link, &frame, deadline)?;
            continue;
        }
        let complete = command.push(packet)?;
        acknowledge(link, &frame, deadline)?;
        if complete {
            return Ok((command.bytes, frame));
        }
        last_fragment = Some(frame);
    }
}

pub(super) fn send_command<const SIZE: usize>(
    link: &mut Link,
    command: &[u8; SIZE],
    last_fragment: &Frame,
    deadline: Instant,
) -> io::Result<()> {
    let length = u16::try_from(SIZE).map_err(|_| invalid("PADP command too large"))?;
    let mut payload = vec![DATA, FIRST | LAST];
    payload.extend(length.to_be_bytes());
    payload.extend(command);
    let frame = Frame::hotsync(HANDSHAKE_TRANSACTION, payload);
    for _ in 0..SEND_ATTEMPTS {
        link.send(&frame, deadline)?;
        let attempt_deadline = deadline.min(Instant::now() + ACK_WAIT);
        loop {
            match link.receive(attempt_deadline) {
                Ok(received) if received == *last_fragment => {
                    acknowledge(link, &received, deadline)?
                }
                Ok(received)
                    if received.transaction == HANDSHAKE_TRANSACTION
                        && received.payload.first() == Some(&ACK) =>
                {
                    let ack = Packet::parse(&received.payload)?;
                    if ack.flags == FIRST | LAST && ack.size == SIZE && ack.body.is_empty() {
                        return Ok(());
                    }
                }
                Ok(_) => (),
                Err(error) if error.kind() == io::ErrorKind::TimedOut => break,
                Err(error) => return Err(error),
            }
        }
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "Palm did not acknowledge the PADP command",
    ))
}

fn acknowledge(link: &mut Link, frame: &Frame, deadline: Instant) -> io::Result<()> {
    let mut header = frame.payload[..Packet::header_len(frame.payload[1])].to_vec();
    header[0] = ACK;
    link.send(&Frame::hotsync(frame.transaction, header), deadline)
}

struct Packet<'a> {
    flags: u8,
    size: usize,
    body: &'a [u8],
}

impl<'a> Packet<'a> {
    fn header_len(flags: u8) -> usize {
        if flags & LONG_SIZE != 0 { 6 } else { 4 }
    }

    fn parse(payload: &'a [u8]) -> io::Result<Self> {
        let flags = *payload.get(1).ok_or_else(|| invalid("short PADP header"))?;
        let header = Self::header_len(flags);
        let body = payload
            .get(header..)
            .ok_or_else(|| invalid("short PADP header"))?;
        let size = if header == 6 {
            u32::from_be_bytes(payload[2..6].try_into().unwrap()) as usize
        } else {
            usize::from(u16::from_be_bytes([payload[2], payload[3]]))
        };
        Ok(Self { flags, size, body })
    }
}

struct Command<const SIZE: usize> {
    bytes: [u8; SIZE],
    used: usize,
}

impl<const SIZE: usize> Default for Command<SIZE> {
    fn default() -> Self {
        Self {
            bytes: [0; SIZE],
            used: 0,
        }
    }
}

impl<const SIZE: usize> Command<SIZE> {
    fn push(&mut self, packet: Packet<'_>) -> io::Result<bool> {
        let first = packet.flags & FIRST != 0;
        let expected_size = if first { SIZE } else { self.used };
        let end = self.used + packet.body.len();
        let last = packet.flags & LAST != 0;
        if packet.flags & !(FIRST | LAST | LONG_SIZE) != 0
            || first != (self.used == 0)
            || packet.size != expected_size
            || packet.body.is_empty()
            || end > SIZE
            || last != (end == SIZE)
        {
            return Err(invalid("invalid PADP fragment length or position"));
        }
        self.bytes[self.used..end].copy_from_slice(packet.body);
        self.used = end;
        Ok(last)
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reassembles_ordered_fragments_and_rejects_wrong_offset() {
        let mut command = Command::<4>::default();
        let first = Packet::parse(&[DATA, FIRST, 0, 4, 1, 2]).unwrap();
        assert!(!command.push(first).unwrap());
        let wrong = Packet::parse(&[DATA, LAST, 0, 1, 3, 4]).unwrap();
        assert_eq!(
            command.push(wrong).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let last = Packet::parse(&[DATA, LAST, 0, 2, 3, 4]).unwrap();
        assert!(command.push(last).unwrap());
        assert_eq!(command.bytes, [1, 2, 3, 4]);
    }
}
