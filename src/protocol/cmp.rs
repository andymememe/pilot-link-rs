//! CMP: Connection Management Protocol
//!
//! The Connection Management Protocol (CMP) provides connection-establishment capabilities featuring baud rate arbitration and exchange of communications software version numbers.

use std::{io, time::Instant};

use super::{
    padp,
    serial::{INITIAL_BAUD, Link},
};

const COMMAND_LEN: usize = 10;
const WAKE: u8 = 1;
const INIT: u8 = 2;
const ABORT: u8 = 3;
const VERSION: [u8; 2] = [1, 2];
const CHANGE_BAUD: u8 = 0x80;
const LONG_PACKETS: u8 = 0x10;
const INCOMPATIBLE_VERSION: u8 = 0x80;

pub(super) fn accept(link: &mut Link, max_baud: u32, deadline: Instant) -> io::Result<u32> {
    let (wake, last_fragment) = padp::receive_command::<COMMAND_LEN>(link, deadline)?;
    if wake[0] != WAKE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected CMP Wake",
        ));
    }
    if wake[2] != VERSION[0] {
        let response = command(
            ABORT,
            INCOMPATIBLE_VERSION,
            u32::from_be_bytes(wake[6..10].try_into().unwrap()),
        );
        padp::send_command(link, &response, &last_fragment, deadline)?;
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "incompatible CMP version",
        ));
    }
    let (baud, response) = initialization(&wake, max_baud)?;
    padp::send_command(link, &response, &last_fragment, deadline)?;
    Ok(baud)
}

fn initialization(wake: &[u8; COMMAND_LEN], max_baud: u32) -> io::Result<(u32, [u8; COMMAND_LEN])> {
    let offered = u32::from_be_bytes(wake[6..10].try_into().unwrap());
    let baud = [115200, 57600, 38400, 19200, INITIAL_BAUD]
        .into_iter()
        .find(|rate| *rate <= offered.min(max_baud))
        .ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, "unsupported CMP baud rate"))?;
    let flags = if baud == INITIAL_BAUD {
        LONG_PACKETS
    } else {
        CHANGE_BAUD
    };
    Ok((baud, command(INIT, flags, baud)))
}

fn command(kind: u8, flags: u8, baud: u32) -> [u8; COMMAND_LEN] {
    let mut payload = [0; COMMAND_LEN];
    payload[0] = kind;
    payload[1] = flags;
    payload[2..4].copy_from_slice(&VERSION);
    payload[6..10].copy_from_slice(&baud.to_be_bytes());
    payload
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_original_handera_init_and_handles_initial_rate() {
        let wake = [1, 0, 1, 2, 0, 0, 0, 1, 0xc2, 0];
        let (baud, init) = initialization(&wake, 115200).unwrap();
        assert_eq!(baud, 115200);
        assert_eq!(init, [2, 0x80, 1, 2, 0, 0, 0, 1, 0xc2, 0]);
        let (_, init) = initialization(&command(WAKE, 0, INITIAL_BAUD), 115200).unwrap();
        assert_eq!(init[1], LONG_PACKETS);
        assert_eq!(
            initialization(&command(WAKE, 0, 2400), 115200)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Unsupported
        );
    }

    #[test]
    fn caps_the_rate_and_keeps_9600_when_requested() {
        let wake = command(WAKE, 0, 115200);
        let (baud, init) = initialization(&wake, 57600).unwrap();
        assert_eq!(baud, 57600);
        assert_eq!(init, [2, CHANGE_BAUD, 1, 2, 0, 0, 0, 0, 0xe1, 0]);
        let (baud, init) = initialization(&wake, 9600).unwrap();
        assert_eq!(baud, 9600);
        assert_eq!(init, [2, LONG_PACKETS, 1, 2, 0, 0, 0, 0, 0x25, 0x80]);
    }
}
