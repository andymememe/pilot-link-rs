use std::net::SocketAddr;

use super::base::{Device, Protocol};

static pilot_socket_list: Option<&'static SocketList<'static>> = None;

#[derive(Clone, Copy)]
pub enum OptLevel {
    LevelDev,    // Device level
    LevelSLP,    // Serial link protocol level
    LevelPADP,   // PADP protocol level
    LevelNET,    // NET protocol level
    LevelSys,    // System protocol level
    LevelCMP,    // CMP protocol level
    LevelDLP,    // Desktop link protocol
    LevelSocket, // Socket level
}

pub struct Socket<'a> {
    pub sd: i32, // Socket descriptor.
    pub socket_type: i32,
    pub protocol: i32, // Usually PF_DLP.
    pub command: i32,
    pub local_addr: &'a SocketAddr,
    pub local_addr_len: usize,
    pub remote_addr: &'a SocketAddr,
    pub remote_addr_len: usize,
    pub protocol_queue: Vec<&'a Protocol>,
    pub protocol_queue_len: i32,
    pub command_queue: Vec<&'a Protocol>,
    pub command_queue_len: i32,
    pub device: &'a Device,    // Low-level device we're talking to
    pub state: i32, // Initially SOCK_CLOSE. setsockopt() with SOCK_STATE to set the state.
    pub honor_rx_timeout: i32, // Honor packet reception timeouts. Set most to 1 of the time to have timeout management on incoming packets. Can be disabled when needed using setsockopt() with SOCK_HONOR_RX_TIMEOUT. This is used, for example, to disable timeouts in dlp_CallApplication() so that lengthy tasks don't return an error.
    pub is_in_command: bool,
    pub accept_timeout: i32,  // Timeout value for call to accept().
    pub dlp_record: i32,      // Index used for some DLP functions.
    pub dlp_version: i32,     // Version of the DLP protocol running on the device.
    pub max_record_size: u64, // Max record size on the device.
    pub last_error: i32,      // Error code returned by the last dlp_* command.
    pub palmos_error: i32, // Palm OS error code returned by the last transaction with the handheld.
}

pub struct SocketList<'a> {
    pub socket: &'a Socket<'a>,
    pub next: Option<&'a SocketList<'a>>,
}

pub fn find_socket_in_list(
    socket_list: Option<&'static SocketList<'static>>,
    sd: i32,
) -> Option<&'static Socket<'static>> {
    let mut elem = socket_list;
    while let Some(entry) = elem {
        if entry.socket.sd == sd {
            return Some(entry.socket);
        }
        elem = entry.next;
    }
    None
}

pub fn find_socket(sd: i32) -> Option<&'static Socket<'static>> {
    find_socket_in_list(pilot_socket_list, sd)
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr};

    use super::*;

    const fn socket(sd: i32) -> Socket<'static> {
        static ADDRESS: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
        static DEVICE: Device = Device {};

        Socket {
            sd,
            socket_type: 0,
            protocol: 0,
            command: 0,
            local_addr: &ADDRESS,
            local_addr_len: 0,
            remote_addr: &ADDRESS,
            remote_addr_len: 0,
            protocol_queue: Vec::new(),
            protocol_queue_len: 0,
            command_queue: Vec::new(),
            command_queue_len: 0,
            device: &DEVICE,
            state: 0,
            honor_rx_timeout: 0,
            is_in_command: false,
            accept_timeout: 0,
            dlp_record: 0,
            dlp_version: 0,
            max_record_size: 0,
            last_error: 0,
            palmos_error: 0,
        }
    }

    #[test]
    fn finds_first_and_later_sockets() {
        static SECOND: SocketList = SocketList {
            socket: &socket(2),
            next: None,
        };
        static FIRST: SocketList = SocketList {
            socket: &socket(1),
            next: Some(&SECOND),
        };

        assert_eq!(
            find_socket_in_list(Some(&FIRST), 1).map(|socket| socket.sd),
            Some(1)
        );
        assert_eq!(
            find_socket_in_list(Some(&FIRST), 2).map(|socket| socket.sd),
            Some(2)
        );
        assert!(find_socket_in_list(Some(&FIRST), 3).is_none());
        assert!(find_socket_in_list(None, 1).is_none());
        assert!(find_socket(1).is_none());
    }
}

// pub fn get_protocol(sd: i32, level: OptLevel) -> Option<&Protocol> {
//     match find_socket(sd) {
//         Some(socket) => {
//             Some()
//         },
//         None => {

//         }
//     }
// }
