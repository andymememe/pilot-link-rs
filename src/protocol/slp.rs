//! SLP: Serial Link Protocol
//!
//! The Serial Link Protocol (SLP) provides an efficient packet send and receive mechanism that is used by the Palm desktop software and debugger.
//! SLP provides robust error detection with CRC-16.
//! SLP is a best-effort protocol; it does not guarantee packet delivery (packet delivery is left to the higher-level protocols).
//! For enhanced error detection and implementation convenience of higher-level protocols, SLP specifies packet type, source, destination, and transaction ID information as an integral part of its data packet structure.

use std::any::Any;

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
