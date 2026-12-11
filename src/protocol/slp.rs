//! SLP: Serial Link Protocol
//!
//! The Serial Link Protocol (SLP) provides an efficient packet send and receive mechanism that is used by the Palm desktop software and debugger.
//! SLP provides robust error detection with CRC-16.
//! SLP is a best-effort protocol; it does not guarantee packet delivery (packet delivery is left to the higher-level protocols).
//! For enhanced error detection and implementation convenience of higher-level protocols, SLP specifies packet type, source, destination, and transaction ID information as an integral part of its data packet structure.

use std::any::Any;
use std::io::{self, Read};

use super::{
    base::Protocol,
    socket::{OptLevel, Socket},
};

const SLP_HEADER_LEN: i32 = 10;
const SLP_FOOTER_LEN: i32 = 2;
const SLP_MTU: i32 = 0xffff;

const SLP_SIG_BYTE1: i32 = 0xbe;
const SLP_SIG_BYTE2: i32 = 0xef;
const SLP_SIG_BYTE3: i32 = 0xed;

const SLP_OFFSET_SIG1: i32 = 0;
const SLP_OFFSET_SIG2: i32 = 1;
const SLP_OFFSET_SIG3: i32 = 2;
const SLP_OFFSET_DEST: i32 = 3;
const SLP_OFFSET_SRC: i32 = 4;
const SLP_OFFSET_TYPE: i32 = 5;
const SLP_OFFSET_SIZE: i32 = 6;
const SLP_OFFSET_TXID: i32 = 8;
const SLP_OFFSET_SUM: i32 = 9;

const SLP_SOCK_DBG: i32 = 0x00;
const SLP_SOCK_CON: i32 = 0x01;
const SLP_SOCK_RUI: i32 = 0x02;
const SLP_SOCK_DLP: i32 = 0x03;

const SLP_TYPE_RDCP: i32 = 0x00;
const SLP_TYPE_PADP: i32 = 0x02;
const SLP_TYPE_LOOP: i32 = 0x03;

const SIGNATURE: [u8; 3] = [
    SLP_SIG_BYTE1 as u8,
    SLP_SIG_BYTE2 as u8,
    SLP_SIG_BYTE3 as u8,
];
const HEADER_LEN: usize = SLP_HEADER_LEN as usize;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Frame {
    pub kind: u8,
    pub transaction: u8,
    pub payload: Vec<u8>,
}

impl Frame {
    pub(super) fn is_hotsync(&self) -> bool {
        self.kind == SLP_TYPE_PADP as u8
    }

    pub(super) fn hotsync(transaction: u8, payload: Vec<u8>) -> Self {
        Self {
            kind: SLP_TYPE_PADP as u8,
            transaction,
            payload,
        }
    }

    pub(super) fn encode(&self) -> io::Result<Vec<u8>> {
        let size = u16::try_from(self.payload.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "SLP payload too large"))?;
        let mut bytes = SIGNATURE.to_vec();
        bytes.extend([SLP_SOCK_DLP as u8, SLP_SOCK_DLP as u8, self.kind]);
        bytes.extend(size.to_be_bytes());
        bytes.push(self.transaction);
        bytes.push(checksum(&bytes));
        bytes.extend(&self.payload);
        bytes.extend(crc(&bytes).to_be_bytes());
        Ok(bytes)
    }
}

#[derive(Default)]
pub(super) struct FrameReader {
    pending: Vec<u8>,
}

impl FrameReader {
    pub(super) fn read(&mut self, mut input: impl Read) -> io::Result<Frame> {
        loop {
            self.fill(&mut input, SIGNATURE.len())?;
            if let Some(start) = self
                .pending
                .windows(SIGNATURE.len())
                .position(|w| w == SIGNATURE)
            {
                self.pending.drain(..start);
                break;
            }
            self.pending
                .drain(..self.pending.len() - (SIGNATURE.len() - 1));
        }
        self.fill(&mut input, HEADER_LEN)?;
        let checksum_offset = SLP_OFFSET_SUM as usize;
        if checksum(&self.pending[..checksum_offset]) != self.pending[checksum_offset] {
            self.pending.drain(..1);
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "SLP header checksum mismatch",
            ));
        }
        let size_offset = SLP_OFFSET_SIZE as usize;
        let payload_len = usize::from(u16::from_be_bytes([
            self.pending[size_offset],
            self.pending[size_offset + 1],
        ]));
        let crc_start = HEADER_LEN + payload_len;
        let frame_len = crc_start + SLP_FOOTER_LEN as usize;
        self.fill(&mut input, frame_len)?;
        let expected_crc =
            u16::from_be_bytes([self.pending[crc_start], self.pending[crc_start + 1]]);
        if crc(&self.pending[..crc_start]) != expected_crc {
            self.pending.drain(..frame_len);
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "SLP frame CRC mismatch",
            ));
        }
        let mut kind = self.pending[SLP_OFFSET_TYPE as usize];
        if self.pending[SLP_OFFSET_DEST as usize] != SLP_SOCK_DLP as u8
            || self.pending[SLP_OFFSET_SRC as usize] != SLP_SOCK_DLP as u8
        {
            kind = 0;
        }
        let frame = Frame {
            kind,
            transaction: self.pending[SLP_OFFSET_TXID as usize],
            payload: self.pending[HEADER_LEN..crc_start].to_vec(),
        };
        self.pending.drain(..frame_len);
        Ok(frame)
    }

    fn fill(&mut self, input: &mut impl Read, length: usize) -> io::Result<()> {
        let mut bytes = [0; 512];
        while self.pending.len() < length {
            match input.read(&mut bytes) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "serial peer disconnected",
                    ));
                }
                Ok(count) => self.pending.extend_from_slice(&bytes[..count]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}

fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().copied().fold(0, u8::wrapping_add)
}

fn crc(bytes: &[u8]) -> u16 {
    let mut remainder = 0u16;
    for &byte in bytes {
        remainder ^= u16::from(byte) << 8;
        for _ in 0..8 {
            let polynomial = if remainder & 0x8000 != 0 { 0x1021 } else { 0 };
            remainder = (remainder << 1) ^ polynomial;
        }
    }
    remainder
}

#[derive(Clone)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct SLPData {
    destination: i32,
    last_destination: i32,
    source: i32,
    last_source: i32,
    slp_type: i32,
    last_slp_type: i32,
    tx_id: u8,
    last_tx_id: u8,
}

impl Default for SLPData {
    fn default() -> Self {
        Self {
            destination: SLP_SOCK_DLP,
            last_destination: -1,
            source: SLP_SOCK_DLP,
            last_source: -1,
            slp_type: SLP_TYPE_PADP,
            last_slp_type: -1,
            tx_id: 0xfe,
            last_tx_id: 0xff,
        }
    }
}

pub fn slp_new() -> Protocol {
    Protocol {
        level: OptLevel::LevelSLP,
        data: Some(Box::new(SLPData::default())),
        dup: slp_dup,
        read: slp_rx,
        write: slp_tx,
        flush: slp_flush,
        get_socket_opt: slp_get_socket_opt,
        set_socket_opt: slp_set_socket_opt,
    }
}

pub fn slp_dup(ps: &'static Protocol) -> Protocol {
    let data = ps
        .data
        .as_deref()
        .map(|value| value.downcast_ref::<SLPData>().expect("expected SLP state"))
        .cloned()
        .unwrap_or_default();

    Protocol {
        level: ps.level,
        data: Some(Box::new(data)),
        dup: ps.dup,
        read: ps.read,
        write: ps.write,
        flush: ps.flush,
        get_socket_opt: ps.get_socket_opt,
        set_socket_opt: ps.set_socket_opt,
    }
}

pub fn slp_rx(socket: &Socket, buf: &Vec<u8>, length: usize, flags: i32) -> isize {
    let i: i32;
    let computed_crc: i32;
    let received_crc: i32;
    let b1: i32;
    let b2: i32;
    let b3: i32;
    let state: i32;
    let packet_len: i32;
    let bytes: i32;
    let header_checksum: u8;
    let protocol: Protocol;
    let next: Protocol;
    let slp_buf: Vec<u8>;
    let data: SLPData;
    let expect = 0;

    0
}

pub fn slp_tx(socket: &Socket, buf: &Vec<u8>, length: usize, flags: i32) -> isize {
    0
}

pub fn slp_flush(ps: &Socket, flags: i32) -> i32 {
    0
}

pub fn slp_get_socket_opt(
    ps: &Socket,
    level: i32,
    option_name: i32,
    option_value: Box<&dyn Any>,
    option_len: &usize,
) -> i32 {
    0
}

pub fn slp_set_socket_opt(
    ps: &Socket,
    level: i32,
    option_name: i32,
    option_value: Box<&dyn Any>,
    option_len: &usize,
) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use super::*;

    #[test]
    fn decodes_handera_wakeup_in_short_reads_and_checks_both_checksums() {
        let bytes = [
            0xbe, 0xef, 0xed, 3, 3, 2, 0, 14, 0xff, 0xaf, 1, 0xc0, 0, 10, 1, 0, 1, 2, 0, 0, 0, 1,
            0xc2, 0, 0x86, 0xb1,
        ];
        let stream = [0, 0xbe].as_slice().chain(bytes.as_slice());
        let frame = FrameReader::default().read(ReadBytewise(stream)).unwrap();
        assert!(frame.is_hotsync());
        assert_eq!(frame.transaction, 0xff);
        assert_eq!(frame.encode().unwrap(), bytes);

        for index in [9, bytes.len() - 1] {
            let mut corrupted = bytes;
            corrupted[index] ^= 1;
            let error = FrameReader::default()
                .read(corrupted.as_slice())
                .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        }
        let error = FrameReader::default()
            .read(&bytes[..bytes.len() - 1])
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    }

    struct ReadBytewise<T>(T);

    impl<T: Read> Read for ReadBytewise<T> {
        fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
            let count = output.len().min(1);
            self.0.read(&mut output[..count])
        }
    }

    #[test]
    fn duplicates_slp_state_without_sharing_it() {
        static ORIGINAL: LazyLock<Protocol> = LazyLock::new(|| {
            let mut protocol = slp_new();
            let state = protocol
                .data
                .as_deref_mut()
                .unwrap()
                .downcast_mut::<SLPData>()
                .unwrap();
            state.tx_id = 0x35;
            protocol
        });

        let duplicate = (ORIGINAL.dup)(&ORIGINAL);
        let original = ORIGINAL
            .data
            .as_deref()
            .unwrap()
            .downcast_ref::<SLPData>()
            .unwrap();
        let copied = duplicate
            .data
            .as_deref()
            .unwrap()
            .downcast_ref::<SLPData>()
            .unwrap();

        assert_eq!(
            SLPData::default(),
            SLPData {
                destination: SLP_SOCK_DLP,
                last_destination: -1,
                source: SLP_SOCK_DLP,
                last_source: -1,
                slp_type: SLP_TYPE_PADP,
                last_slp_type: -1,
                tx_id: 0xfe,
                last_tx_id: 0xff,
            }
        );
        assert_eq!(copied.tx_id, 0x35);
        assert!(!std::ptr::eq(original, copied), "SLP state must be copied");
        assert_eq!(copied, original);
    }
}
