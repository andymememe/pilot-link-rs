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
const ABORT: u8 = 8;
const FIRST: u8 = 0x80;
const LAST: u8 = 0x40;
const LONG_SIZE: u8 = 0x10;
const MEMORY_ERROR: u8 = 0x20;
const HANDSHAKE_TRANSACTION: u8 = 0xff;
const ACK_WAIT: Duration = Duration::from_secs(2);
const SEND_ATTEMPTS: usize = 3;
// The M3 commands need only short DLP arguments and at most one page of DB metadata.
const MAX_RESPONSE: usize = u16::MAX as usize;

pub(super) fn receive_command<const SIZE: usize>(
    link: &mut Link,
    deadline: Instant,
) -> io::Result<([u8; SIZE], Frame)> {
    let (bytes, last) = receive_message(
        link,
        HANDSHAKE_TRANSACTION,
        None,
        None,
        Some(SIZE),
        deadline,
    )?;
    Ok((
        bytes
            .try_into()
            .map_err(|_| invalid("wrong CMP message length"))?,
        last,
    ))
}

pub(super) fn send_command<const SIZE: usize>(
    link: &mut Link,
    command: &[u8; SIZE],
    last_fragment: &Frame,
    deadline: Instant,
) -> io::Result<()> {
    send_message(
        link,
        HANDSHAKE_TRANSACTION,
        command,
        Some(last_fragment),
        deadline,
    )?;
    Ok(())
}

/// Transaction sequencing for a desktop accepting a handheld HotSync connection.
pub(super) struct Exchange {
    transaction: u8,
    last_response: Option<Frame>,
}

impl Default for Exchange {
    fn default() -> Self {
        Self {
            transaction: 1,
            last_response: None,
        }
    }
}

impl Exchange {
    pub(super) fn request(
        &mut self,
        link: &mut Link,
        message: &[u8],
        deadline: Instant,
    ) -> io::Result<Vec<u8>> {
        let first = send_message(
            link,
            self.transaction,
            message,
            self.last_response.as_ref(),
            deadline,
        )?;
        let (mut bytes, last) = receive_message(
            link,
            self.transaction,
            first,
            self.last_response.as_ref(),
            None,
            deadline,
        )?;
        self.last_response = Some(last);
        if let Some(count) = super::dlp::file_count(message, &bytes)? {
            let (data, last) = receive_message(
                link,
                self.transaction,
                None,
                self.last_response.as_ref(),
                Some(count),
                deadline,
            )?;
            self.last_response = Some(last);
            bytes.extend(data);
            self.transaction = if self.transaction >= 0xfd {
                1
            } else {
                self.transaction + 1
            };
        } else {
            self.transaction = next_transaction(self.transaction);
        }
        Ok(bytes)
    }
}

fn next_transaction(transaction: u8) -> u8 {
    if transaction >= 0xfd {
        transaction - 0xfc
    } else {
        transaction + 2
    }
}

fn receive_message(
    link: &mut Link,
    transaction: u8,
    mut first_frame: Option<Frame>,
    previous_response: Option<&Frame>,
    exact_size: Option<usize>,
    deadline: Instant,
) -> io::Result<(Vec<u8>, Frame)> {
    let mut message = Message::default();
    let mut last_fragment = None;
    loop {
        let frame = match first_frame.take() {
            Some(frame) => frame,
            None => link.receive(deadline)?,
        };
        check_abort(&frame, transaction)?;
        if last_fragment.as_ref() == Some(&frame) || previous_response == Some(&frame) {
            acknowledge(link, &frame, deadline)?;
            continue;
        }
        if exact_size.is_some()
            && transaction != HANDSHAKE_TRANSACTION
            && frame.transaction != transaction
        {
            return Err(invalid("unexpected FileRead transaction"));
        }
        if frame.transaction != transaction || frame.payload.first() != Some(&DATA) {
            continue;
        }
        let complete = message.push(Packet::parse(&frame.payload)?, exact_size)?;
        acknowledge(link, &frame, deadline)?;
        if complete {
            return Ok((message.bytes, frame));
        }
        last_fragment = Some(frame);
    }
}

fn send_message(
    link: &mut Link,
    transaction: u8,
    command: &[u8],
    last_fragment: Option<&Frame>,
    deadline: Instant,
) -> io::Result<Option<Frame>> {
    let length = u16::try_from(command.len()).map_err(|_| invalid("PADP command too large"))?;
    const MTU: usize = 1024;
    for (i, chunk) in command.chunks(MTU).enumerate() {
        let offset = (i * MTU) as u16;
        let frame = outgoing(transaction, length, offset, chunk);
        if let Some(reply) = send_fragment(link, &frame, last_fragment, deadline)? {
            return Ok(Some(reply));
        }
    }
    Ok(None)
}

fn outgoing(transaction: u8, length: u16, offset: u16, chunk: &[u8]) -> Frame {
    let mut flags = if offset == 0 { FIRST } else { 0 };
    if usize::from(offset) + chunk.len() == usize::from(length) {
        flags |= LAST;
    }
    let mut payload = vec![DATA, flags];
    payload.extend(if offset == 0 { length } else { offset }.to_be_bytes());
    payload.extend(chunk);
    Frame::hotsync(transaction, payload)
}

fn send_fragment(
    link: &mut Link,
    frame: &Frame,
    last_fragment: Option<&Frame>,
    deadline: Instant,
) -> io::Result<Option<Frame>> {
    let transaction = frame.transaction;
    let sent = Packet::parse(&frame.payload)?;
    for _ in 0..SEND_ATTEMPTS {
        link.send(frame, deadline)?;
        let attempt_deadline = deadline.min(Instant::now() + ACK_WAIT);
        loop {
            match link.receive(attempt_deadline) {
                Ok(received) => {
                    check_abort(&received, transaction)?;
                    if last_fragment == Some(&received) {
                        acknowledge(link, &received, deadline)?;
                        continue;
                    }
                    if received.transaction != transaction {
                        continue;
                    }
                    match received.payload.first() {
                        Some(&ACK) => {
                            let ack = Packet::parse(&received.payload)?;
                            if ack.flags & MEMORY_ERROR != 0 {
                                return Err(invalid("Palm reported a PADP memory error"));
                            }
                            if matches_ack(
                                &sent,
                                &ack,
                                transaction == HANDSHAKE_TRANSACTION && link.is_bluetooth(),
                            ) {
                                return Ok(None);
                            }
                        }
                        // A response on the same DLP transaction also confirms delivery.
                        Some(&DATA) if transaction != HANDSHAKE_TRANSACTION => {
                            return Ok(Some(received));
                        }
                        _ => (),
                    }
                }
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

fn matches_ack(sent: &Packet<'_>, ack: &Packet<'_>, bluetooth_cmp: bool) -> bool {
    if (ack.flags & !LONG_SIZE) != sent.flags {
        return false;
    }
    // Palm TX appends two opaque bytes after the short Bluetooth CMP ACK header.
    ack.size == sent.size
        && (ack.body.is_empty()
            || (bluetooth_cmp && ack.flags & LONG_SIZE == 0 && ack.body.len() == 2))
}

#[cfg(test)]
#[test]
fn padded_cmp_ack_is_accepted_only_in_bluetooth_handshake() {
    let init = Packet::parse(&[DATA, FIRST | LAST, 0, 10]).unwrap();
    let palm = Packet::parse(&[ACK, FIRST | LAST, 0, 10, 0x9f, 0xee]).unwrap();
    assert!(matches_ack(&init, &palm, true));
    assert!(!matches_ack(&init, &palm, false));
    let normal = Packet::parse(&[ACK, FIRST | LAST, 0, 10]).unwrap();
    assert!(matches_ack(&init, &normal, false));
    for bytes in [
        [ACK, FIRST | LAST, 0, 9, 0x9f, 0xee],
        [ACK, FIRST, 0, 10, 0x9f, 0xee],
    ] {
        assert!(!matches_ack(&init, &Packet::parse(&bytes).unwrap(), true));
    }
}

fn check_abort(frame: &Frame, transaction: u8) -> io::Result<()> {
    // HandEra 330 may use the reserved CMP transaction for a DLP cancellation.
    if transaction != HANDSHAKE_TRANSACTION
        && (frame.transaction == transaction || frame.transaction == HANDSHAKE_TRANSACTION)
        && frame.payload == [ABORT, 0, 0, 0]
    {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionAborted,
            "Palm cancelled HotSync",
        ));
    }
    Ok(())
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

#[derive(Default)]
struct Message {
    bytes: Vec<u8>,
    size: usize,
}

impl Message {
    fn push(&mut self, packet: Packet<'_>, exact_size: Option<usize>) -> io::Result<bool> {
        if packet.flags & MEMORY_ERROR != 0 {
            return Err(invalid("Palm reported a PADP memory error"));
        }
        let first = packet.flags & FIRST != 0;
        let used = self.bytes.len();
        let size = if first { packet.size } else { self.size };
        let end = used + packet.body.len();
        let last = packet.flags & LAST != 0;
        if packet.flags & !(FIRST | LAST | LONG_SIZE) != 0
            || first != (used == 0)
            || (!first && packet.size != used)
            || size > MAX_RESPONSE
            || exact_size.is_some_and(|expected| size != expected)
            || packet.body.is_empty()
            || end > size
            || last != (end == size)
        {
            return Err(invalid("invalid PADP fragment length or position"));
        }
        self.size = size;
        self.bytes.extend_from_slice(packet.body);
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
        let mut command = Message::default();
        let first = Packet::parse(&[DATA, FIRST, 0, 4, 1, 2]).unwrap();
        assert!(!command.push(first, Some(4)).unwrap());
        let wrong = Packet::parse(&[DATA, LAST, 0, 1, 3, 4]).unwrap();
        assert_eq!(
            command.push(wrong, Some(4)).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let last = Packet::parse(&[DATA, LAST, 0, 2, 3, 4]).unwrap();
        assert!(command.push(last, Some(4)).unwrap());
        assert_eq!(command.bytes, [1, 2, 3, 4]);
    }

    #[test]
    fn advances_past_the_receive_transaction_and_wraps() {
        assert_eq!(next_transaction(1), 3);
        assert_eq!(next_transaction(0xfb), 0xfd);
        assert_eq!(next_transaction(0xfd), 1);
    }

    #[test]
    fn detects_handera_abort_on_the_reserved_transaction_during_dlp() {
        let frame = Frame::hotsync(0xff, vec![ABORT, 0, 0, 0]);
        assert_eq!(
            check_abort(&frame, 3).unwrap_err().kind(),
            io::ErrorKind::ConnectionAborted
        );
        assert!(check_abort(&frame, 0xff).is_ok());
    }

    #[test]
    fn outgoing_fragments_use_total_then_offsets() {
        let mut message = Message::default();
        for (offset, flags, len) in [(0, FIRST, 1024), (1024, 0, 1024), (2048, LAST, 11)] {
            let frame = outgoing(7, 2059, offset, &vec![42; len]);
            let packet = Packet::parse(&frame.payload).unwrap();
            assert_eq!(packet.flags, flags);
            assert_eq!(message.push(packet, None).unwrap(), flags == LAST);
        }
        assert_eq!(message.bytes, vec![42; 2059]);
    }
}
