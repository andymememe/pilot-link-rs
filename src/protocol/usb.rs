//! One native Palm USB HotSync operation. No driver changes or device resets.
use std::{
    collections::VecDeque,
    io::{self, Read},
    thread,
    time::{Duration, Instant},
};

use nusb::{
    DeviceInfo, Endpoint, MaybeFuture,
    descriptors::{ConfigurationDescriptor, TransferType},
    transfer::{Buffer, Bulk, ControlIn, ControlType, In, Out, Recipient, TransferError},
};

use super::{
    cmp,
    net::NetSession,
    padp::Exchange,
    serial::{Link, deadline_after, remaining},
};

fn invalid(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Profile {
    Visor,
    Standard,
    RepeatedInfo,
}

// Product IDs identify a USB protocol family, not a unique handheld model.
fn profile(vendor: u16, product: u16) -> Option<Profile> {
    match (vendor, product) {
        (0x054c, 0x0066) => Some(Profile::Visor),
        (0x0830, 0x0003) | (0x054c, 0x0144) => Some(Profile::Standard),
        (0x0830, 0x0061) => Some(Profile::RepeatedInfo),
        _ => None,
    }
}

fn unique<T>(mut candidates: impl Iterator<Item = T>) -> io::Result<Option<T>> {
    let first = candidates.next();
    if candidates.next().is_some() {
        return Err(invalid(
            "multiple Palm USB candidates; connect only one handheld",
        ));
    }
    Ok(first)
}

fn wait_device(deadline: Instant) -> io::Result<(DeviceInfo, Profile)> {
    loop {
        remaining(deadline)?;
        let devices = nusb::list_devices().wait().map_err(io::Error::other)?;
        if let Some(candidate) =
            unique(devices.filter_map(|d| profile(d.vendor_id(), d.product_id()).map(|p| (d, p))))?
        {
            return Ok(candidate);
        }
        thread::sleep(remaining(deadline)?.min(Duration::from_millis(100)));
    }
}

#[derive(Debug)]
struct Ports {
    interface: u8,
    inputs: u16,
    outputs: u16,
}

impl Ports {
    fn inspect(config: ConfigurationDescriptor<'_>, profile: Profile) -> io::Result<Self> {
        let mut found = None;
        for interface in config.interface_alt_settings() {
            if interface.alternate_setting() != 0 || !matches!(interface.class(), 0 | 0xff) {
                continue;
            }
            let mut ports = Self {
                interface: interface.interface_number(),
                inputs: 0,
                outputs: 0,
            };
            for ep in interface.endpoints() {
                if ep.transfer_type() != TransferType::Bulk {
                    continue;
                }
                let address = ep.address();
                // SJ30 also exposes a 16-byte non-HotSync pair on port 1.
                let packet = if profile == Profile::Visor && address & 15 == 1 {
                    16
                } else {
                    64
                };
                if address & 0x70 != 0 || address & 15 == 0 || ep.max_packet_size() != packet {
                    return Err(invalid("unexpected Palm USB bulk descriptor"));
                }
                let mask = if address & 0x80 != 0 {
                    &mut ports.inputs
                } else {
                    &mut ports.outputs
                };
                let bit = 1 << (address & 15);
                if *mask & bit != 0 {
                    return Err(invalid("duplicate USB endpoint"));
                }
                *mask |= bit;
            }
            if ports.inputs != 0 && ports.outputs != 0 && found.replace(ports).is_some() {
                return Err(invalid("ambiguous USB HotSync interfaces"));
            }
        }
        found.ok_or_else(|| invalid("no Palm USB bulk interface in active configuration"))
    }

    fn select(&self, info: &[u8]) -> io::Result<(u8, u8)> {
        // Palm extended connection information: 4-byte prefix, up to two 8-byte ports.
        let [count @ 1..=2, split @ 0..=1, _, _, entries @ ..] = info else {
            return Err(invalid("invalid Palm connection information"));
        };
        let entries = entries
            .get(..usize::from(*count) * 8)
            .ok_or_else(|| invalid("truncated Palm port table"))?;
        let mut sync = entries
            .as_chunks::<8>()
            .0
            .iter()
            .filter(|e| &e[..4] == b"cnys");
        let entry = sync
            .next()
            .ok_or_else(|| invalid("missing USB HotSync port"))?;
        if sync.next().is_some() {
            return Err(invalid("ambiguous USB HotSync ports"));
        }
        let (input, output) = if *split == 1 {
            (entry[5] >> 4, entry[5] & 15)
        } else {
            (entry[4], entry[4])
        };
        if input > 15
            || output > 15
            || self.inputs & (1 << input) == 0
            || self.outputs & (1 << output) == 0
        {
            return Err(invalid("HotSync endpoints do not match active interface"));
        }
        Ok((0x80 | input, output))
    }
}

fn initialize(
    profile: Profile,
    ports: &Ports,
    mut query: impl FnMut(u8, u16) -> io::Result<Vec<u8>>,
) -> io::Result<Option<(u8, u8)>> {
    if profile == Profile::Visor {
        if ports.interface != 0
            || ports.inputs != 6
            || ports.outputs != 6
            || query(3, 6)? != [2, 0, 0, 1, 2, 2]
        {
            return Err(invalid("unexpected SJ30 Visor port map"));
        }
        if query(1, 2)? != [1, 0] {
            return Err(invalid("unexpected SJ30 bytes-available reply"));
        }
        return Ok(Some((0x82, 2)));
    }
    let info = match query(4, 20) {
        Ok(info) => info,
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(None),
        Err(e) => return Err(e),
    };
    // A charging TX re-enumerates on HotSync. Never use the charging handle for bulk I/O.
    if profile == Profile::RepeatedInfo
        && info.len() >= 12
        && info[..2] == [1, 1]
        && &info[4..8] == b"Grhc"
    {
        return Ok(None);
    }
    let pair = ports.select(&info)?;
    if profile == Profile::RepeatedInfo {
        for _ in 0..2 {
            if ports.select(&query(4, 20)?)? != pair {
                return Err(invalid("USB HotSync endpoints changed"));
            }
        }
    } else if query(1, 2)?.len() != 2 {
        return Err(invalid("short USB bytes-available reply"));
    }
    Ok(Some(pair))
}

fn transfer_error(error: TransferError) -> io::Error {
    match error {
        TransferError::Cancelled => {
            io::Error::new(io::ErrorKind::TimedOut, "USB transfer timed out")
        }
        TransferError::Disconnected => io::Error::new(
            io::ErrorKind::ConnectionAborted,
            "USB disconnected; reconnect and start HotSync again",
        ),
        _ => {
            let source = io::Error::from(error);
            io::Error::new(
                source.kind(),
                format!("USB transfer failed: {source}; reconnect and start HotSync again"),
            )
        }
    }
}

struct Endpoints {
    profile: Profile,
    input: Endpoint<Bulk, In>,
    output: Endpoint<Bulk, Out>,
}

impl Endpoints {
    fn open(deadline: Instant) -> io::Result<Self> {
        let mut charging: Option<DeviceInfo> = None;
        loop {
            let (info, profile) = wait_device(deadline)?;
            if let Some(previous) = &charging
                && (info.bus_id() != previous.bus_id()
                    || info.port_chain() != previous.port_chain()
                    || info.vendor_id() != previous.vendor_id()
                    || info.product_id() != previous.product_id())
            {
                return Err(invalid("Palm USB device changed while waiting for HotSync"));
            }
            if let Some(endpoints) = Self::try_open(&info, profile, deadline, charging.is_some())? {
                return Ok(endpoints);
            }
            charging = Some(info);
            thread::sleep(remaining(deadline)?.min(Duration::from_millis(500)));
        }
    }

    fn try_open(
        info: &DeviceInfo,
        profile: Profile,
        deadline: Instant,
        charging: bool,
    ) -> io::Result<Option<Self>> {
        remaining(deadline)?;
        let device = info.open().wait().map_err(|e| {
            io::Error::other(format!(
                "opening USB device (check driver and permissions): {e}"
            ))
        })?;
        let desc = device.device_descriptor();
        if (desc.vendor_id(), desc.product_id()) != (info.vendor_id(), info.product_id()) {
            return Err(invalid("USB device changed during open"));
        }
        let ports = Ports::inspect(
            device.active_configuration().map_err(io::Error::other)?,
            profile,
        )?;
        remaining(deadline)?;
        let interface = device.claim_interface(ports.interface).wait().map_err(|e| {
            io::Error::other(format!(
                "claiming USB interface {} (check driver, permissions and competing software): {e}",
                ports.interface
            ))
        })?;
        if !matches!(interface.descriptor(), Some(desc) if desc.alternate_setting() == 0) {
            return Err(invalid(
                "USB interface alternate setting changed during open",
            ));
        }
        let Some((input, output)) = initialize(profile, &ports, |request, length| {
            interface
                .control_in(
                    ControlIn {
                        control_type: ControlType::Vendor,
                        recipient: Recipient::Endpoint,
                        request,
                        value: 0,
                        index: 0,
                        length,
                    },
                    remaining(deadline)?,
                )
                .wait()
                .map_err(|e| {
                    // The old charging interface may stall just before Windows removes it.
                    // Only the first query may request re-enumeration.
                    if charging && matches!(e, TransferError::Stall | TransferError::Disconnected) {
                        return io::Error::new(io::ErrorKind::WouldBlock, e);
                    }
                    let error = transfer_error(e);
                    io::Error::new(
                        error.kind(),
                        format!("USB control request {request:#04x}: {error}"),
                    )
                })
        })?
        else {
            return Ok(None);
        };
        Ok(Some(Self {
            profile,
            input: interface.endpoint(input).map_err(io::Error::other)?,
            output: interface.endpoint(output).map_err(io::Error::other)?,
        }))
    }
}

trait BulkIo: Send {
    fn packet(&mut self, timeout: Duration) -> io::Result<Vec<u8>>;
    fn send(&mut self, bytes: &[u8], timeout: Duration) -> io::Result<()>;
}

impl BulkIo for Endpoints {
    fn packet(&mut self, timeout: Duration) -> io::Result<Vec<u8>> {
        // One packet at a time: a full-sized last packet need not be followed by a ZLP.
        self.input
            .transfer_blocking(Buffer::new(self.input.max_packet_size()), timeout)
            .into_result()
            .map(Buffer::into_vec)
            .map_err(transfer_error)
    }

    fn send(&mut self, bytes: &[u8], timeout: Duration) -> io::Result<()> {
        let done = self.output.transfer_blocking(Buffer::from(bytes), timeout);
        done.status.map_err(transfer_error)?;
        if done.actual_len != bytes.len() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "incomplete USB bulk write",
            ));
        }
        Ok(())
    }
}

pub(super) struct Pipe {
    io: Box<dyn BulkIo>,
    pending: VecDeque<u8>,
}

impl Pipe {
    fn fill(&mut self, size: usize, deadline: Instant) -> io::Result<()> {
        while self.pending.len() < size {
            let bytes = self.io.packet(remaining(deadline)?)?;
            self.pending.extend(bytes);
        }
        Ok(())
    }

    pub(super) fn read(&mut self, bytes: &mut [u8], deadline: Instant) -> io::Result<usize> {
        if bytes.is_empty() {
            return Ok(0);
        }
        remaining(deadline)?;
        self.fill(1, deadline)?;
        self.pending.read(bytes)
    }

    pub(super) fn send(&mut self, bytes: &[u8], deadline: Instant) -> io::Result<()> {
        self.io.send(bytes, remaining(deadline)?)
    }
}

enum Protocol {
    Padp(Link, Exchange),
    Net(NetSession),
}

/// A single native USB connection. Only exposed through the read-only DLP path.
pub struct UsbSession(Protocol);

impl UsbSession {
    pub(super) fn uses_padp(&self) -> bool {
        matches!(self.0, Protocol::Padp(..))
    }

    pub fn accept(timeout: Duration) -> io::Result<Self> {
        let deadline = deadline_after(timeout)?;
        let endpoints = Endpoints::open(deadline)?;
        Self::handshake(endpoints.profile, Box::new(endpoints), deadline)
    }

    fn handshake(profile: Profile, io: Box<dyn BulkIo>, deadline: Instant) -> io::Result<Self> {
        let mut pipe = Pipe {
            io,
            pending: VecDeque::new(),
        };
        pipe.fill(10, deadline)?;
        // Keep all bytes for the selected parser, even when the first USB
        // packet also contains the start of the next frame.
        match pipe.pending.make_contiguous()[..10] {
            [0xbe, 0xef, 0xed, ..] if profile != Profile::Visor => {
                let mut link = Link::usb(pipe);
                // Negotiate CMP's logical rate but never configure a UART on USB.
                cmp::accept(&mut link, u32::MAX, deadline)?;
                Ok(Self(Protocol::Padp(link, Exchange::default())))
            }
            [1, id, 0, 0, 0, 22, 0x90, 1, ..] => NetSession::usb(pipe, id, deadline)
                .map(Protocol::Net)
                .map(Self),
            [0x90, 1, 0, 0, 0, 0, 0, 0, 0, 0x20] if profile != Profile::Visor => {
                // The original NET receiver synthesizes transaction 1 when
                // the initial six-byte header is missing.
                for byte in [1, 1, 0, 0, 0, 22].into_iter().rev() {
                    pipe.pending.push_front(byte);
                }
                NetSession::usb(pipe, 1, deadline)
                    .map(Protocol::Net)
                    .map(Self)
            }
            _ => Err(invalid("unrecognized USB HotSync wake-up")),
        }
    }

    pub(super) fn request(&mut self, data: &[u8], deadline: Instant) -> io::Result<Vec<u8>> {
        match &mut self.0 {
            Protocol::Padp(link, exchange) => exchange.request(link, data, deadline),
            Protocol::Net(session) => session.request(data, deadline),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{dlp::ReadSession, slp::Frame};
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Replay {
        packets: VecDeque<Vec<u8>>,
        writes: Arc<Mutex<Vec<Vec<u8>>>>,
    }

    impl BulkIo for Replay {
        fn packet(&mut self, _: Duration) -> io::Result<Vec<u8>> {
            self.packets
                .pop_front()
                .ok_or_else(|| transfer_error(TransferError::Disconnected))
        }

        fn send(&mut self, bytes: &[u8], _: Duration) -> io::Result<()> {
            self.writes.lock().unwrap().push(bytes.to_vec());
            Ok(())
        }
    }

    impl Replay {
        fn fragmented(bytes: &[u8]) -> Self {
            let mut replay = Self::default();
            replay.packets.push_back(Vec::new());
            replay.packets.extend(bytes.chunks(7).map(<[u8]>::to_vec));
            replay
        }

        fn start(self) -> io::Result<UsbSession> {
            UsbSession::handshake(
                Profile::Standard,
                Box::new(self),
                Instant::now() + Duration::from_secs(2),
            )
        }
    }

    fn replies() -> [Vec<u8>; 4] {
        [
            vec![0x92, 1, 0, 0, 0x20, 10, 4, 0x10, 0x30, 0, 0, 0, 0, 0, 0, 0],
            vec![0xae, 0, 0, 0],
            vec![0x96, 0, 0, 5],
            vec![0xaf, 0, 0, 0],
        ]
    }

    fn list(peer: Replay) {
        let session = ReadSession::Usb(peer.start().unwrap());
        let inventory = session.list_ram_databases(Duration::from_secs(2)).unwrap();
        assert!(inventory.databases.is_empty());
        assert_eq!(inventory.system.rom_version, 0x04103000);
    }

    fn net_frame(id: u8, body: &[u8]) -> Vec<u8> {
        let mut bytes = vec![1, id, 0, 0, 0, body.len() as u8];
        bytes.extend(body);
        bytes
    }

    fn net_handshake(headerless: bool) -> Vec<u8> {
        let id = if headerless { 1 } else { 255 };
        let mut wake = vec![0; 22];
        wake[..2].copy_from_slice(&[0x90, 1]);
        wake[9] = 0x20;
        wake[13] = 8;
        let mut bytes = if headerless {
            wake
        } else {
            net_frame(id, &wake)
        };
        let mut answer = [0; 50];
        answer[..2].copy_from_slice(&[0x92, 1]);
        bytes.extend(net_frame(id, &answer));
        bytes.extend(net_frame(id, &[0x93, 0, 0, 0, 0, 0, 0, 0]));
        bytes
    }

    #[test]
    fn net_wake_with_or_without_header_runs_dlp_through_end_of_sync() {
        for headerless in [false, true] {
            let mut bytes = net_handshake(headerless);
            for (id, body) in replies().iter().enumerate() {
                bytes.extend(net_frame(id as u8, body));
            }
            let peer = Replay::fragmented(&bytes);
            let writes = peer.writes.clone();
            list(peer);
            let writes = writes.lock().unwrap();
            assert_eq!(writes[0][1], if headerless { 1 } else { 255 });
            assert_eq!(
                writes.iter().map(|packet| packet[6]).collect::<Vec<_>>(),
                [0x12, 0x13, 0x12, 0x2e, 0x16, 0x2f]
            );
        }
    }

    #[test]
    fn vfs_padp_keeps_read_id_until_data_then_restores_normal_step() {
        let frame = |id, payload| Frame::hotsync(id, payload).encode().unwrap();
        let mut bytes = frame(255, vec![1, 0xc0, 0, 10, 1, 0, 1, 2, 0, 0, 0, 1, 0xc2, 0]);
        bytes.extend(frame(255, vec![2, 0xc0, 0, 10]));
        for id in 1..=0x14 {
            let count = frame(id, vec![1, 0xc0, 0, 10, 0xc7, 1, 0, 0, 32, 4, 0, 0, 0, 1]);
            bytes.extend(&count);
            bytes.extend(&count);
            bytes.extend(frame(id, vec![1, 0xd0, 0, 0, 0, 1, id]));
        }
        for id in [0x15, 0x17] {
            bytes.extend(frame(id, vec![1, 0xc0, 0, 4, 0xc5, 0, 0, 0]));
        }
        let mut session = Replay::fragmented(&bytes).start().unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        for id in 1..=0x14 {
            let reply = session
                .request(&[0x47, 1, 32, 8, 0, 0, 0, 1, 0, 0, 0, 2], deadline)
                .unwrap();
            assert_eq!(reply[10..], [id]);
        }
        for _ in 0..2 {
            session.request(&[0x45, 0], deadline).unwrap();
        }
    }
    #[test]
    fn cmp_wake_and_padp_replies_cross_bulk_boundaries() {
        let frame = |id, payload| Frame::hotsync(id, payload).encode().unwrap();
        let mut bytes = frame(255, vec![1, 0xc0, 0, 10, 1, 0, 1, 2, 0, 0, 0, 1, 0xc2, 0]);
        bytes.extend(frame(255, vec![2, 0xc0, 0, 10]));
        for (i, body) in replies().iter().enumerate() {
            let mut data = vec![1, 0xc0, 0, body.len() as u8];
            data.extend(body);
            // PADP advances by two per DLP exchange, unlike NET.
            bytes.extend(frame(2 * i as u8 + 1, data));
        }
        let peer = Replay::fragmented(&bytes);
        let writes = peer.writes.clone();
        list(peer);
        let writes = writes.lock().unwrap();
        let sent: Vec<_> = writes
            .iter()
            .filter(|packet| packet[10] == 1)
            .map(|packet| packet[14])
            .collect();
        assert_eq!(sent, [2, 0x12, 0x2e, 0x16, 0x2f]);
    }

    #[test]
    fn fetch_and_backup_read_one_nonempty_item_without_writes() {
        use crate::protocol::dlp::Item;
        for resource in [false, true] {
            let mut page = vec![0; 58];
            page[..11].copy_from_slice(&[0x96, 1, 0, 0, 0x20, 52, 0, 0, 0, 1, 48]);
            page[13] = u8::from(resource);
            page[14..22].copy_from_slice(b"DATAM4aa");
            page[54..56].copy_from_slice(b"DB");
            let item = if resource {
                vec![
                    0xa3, 1, 0, 0, 0x20, 13, b'T', b'E', b'S', b'T', 0, 7, 0, 0, 0, 3, 1, 2, 3,
                ]
            } else {
                vec![
                    0xa0, 1, 0, 0, 0x20, 13, 0, 0, 0, 7, 0, 0, 0, 3, 0, 0, 1, 2, 3,
                ]
            };
            let [sys, open, not_found, end] = replies();
            let mut bytes = net_handshake(false);
            for (id, reply) in [
                sys,
                open,
                page,
                not_found,
                vec![0x97, 1, 0, 0, 0x20, 1, 7],
                vec![0xab, 1, 0, 0, 0x20, 2, 0, 1],
                vec![0x9b, 0, 0, 5],
                vec![0x9d, 0, 0, 5],
                item,
                vec![0x99, 0, 0, 0],
                end,
            ]
            .iter()
            .enumerate()
            {
                bytes.extend(net_frame(id as u8, reply));
            }
            for selection in [None, Some(b"DB".as_slice())] {
                let peer = Replay::fragmented(&bytes);
                let writes = peer.writes.clone();
                let session = ReadSession::Usb(peer.start().unwrap());
                let mut saved = 0;
                session
                    .retrieve(
                        Duration::from_secs(2),
                        selection,
                        |db| {
                            let expected = if resource {
                                Item::Resource {
                                    kind: *b"TEST",
                                    id: 7,
                                    data: vec![1, 2, 3],
                                }
                            } else {
                                Item::Record {
                                    uid: 7,
                                    attributes: 0,
                                    category: 0,
                                    data: vec![1, 2, 3],
                                }
                            };
                            assert_eq!(db.items, [expected]);
                            saved += 1;
                            Ok(())
                        },
                        |_, _| panic!("unexpected exclusion"),
                    )
                    .unwrap();
                assert_eq!(saved, 1);
                let writes = writes.lock().unwrap();
                assert_eq!(writes[6][11], 0x90); // read-only, including private records
                let commands: Vec<_> = writes[2..].iter().map(|packet| packet[6]).collect();
                assert_eq!(
                    commands,
                    [
                        0x12,
                        0x2e,
                        0x16,
                        0x16,
                        0x17,
                        0x2b,
                        0x1b,
                        0x1d,
                        if resource { 0x23 } else { 0x20 },
                        0x19,
                        0x2f
                    ]
                );
            }
        }
    }

    #[test]
    fn malformed_or_disconnected_peer_never_completes_a_session() {
        let peer = Replay::fragmented(&[0; 10]);
        let writes = peer.writes.clone();
        assert_eq!(
            peer.start().err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(writes.lock().unwrap().is_empty());
        let data = net_handshake(false);
        let peer = Replay::fragmented(&data[..data.len() - 1]);
        assert_eq!(
            peer.start().err().unwrap().kind(),
            io::ErrorKind::ConnectionAborted
        );
        let mut wrong = data.clone();
        wrong.extend(net_frame(7, &replies()[0]));
        let mut session = Replay::fragmented(&wrong).start().unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        assert_eq!(
            session.request(&[0x12, 0], deadline).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            session.request(&[0x19, 0], deadline).unwrap_err().kind(),
            io::ErrorKind::NotConnected
        );
        let late = UsbSession::handshake(
            Profile::Standard,
            Box::new(Replay::default()),
            Instant::now(),
        );
        assert_eq!(late.err().unwrap().kind(), io::ErrorKind::TimedOut);
        assert_eq!(
            transfer_error(TransferError::Cancelled).kind(),
            io::ErrorKind::TimedOut
        );
    }

    fn config(interfaces: &[&[u8]]) -> Vec<u8> {
        let mut bytes = vec![9, 2, 0, 0, interfaces.len() as u8, 1, 0, 0x80, 50];
        for (index, eps) in interfaces.iter().enumerate() {
            bytes.extend([9, 4, index as u8, 0, eps.len() as u8, 0xff, 0, 0, 0]);
            for &address in *eps {
                bytes.extend([7, 5, address, 2, 64, 0, 0]);
            }
        }
        let len = bytes.len() as u16;
        bytes[2..4].copy_from_slice(&len.to_le_bytes());
        bytes
    }

    fn inspect(interfaces: &[&[u8]]) -> io::Result<Ports> {
        Ports::inspect(
            ConfigurationDescriptor::new(&config(interfaces)).unwrap(),
            Profile::Standard,
        )
    }

    #[test]
    fn vfs_sj30_visor_ports() {
        let mut desc = config(&[&[0x81, 1, 0x82, 2]]);
        desc[22] = 16;
        desc[29] = 16;
        let cfg = ConfigurationDescriptor::new(&desc).unwrap();
        assert!(Ports::inspect(cfg, Profile::Standard).is_err());
        let device = profile(0x054c, 0x0066).expect("SJ30 profile");
        let ports = Ports::inspect(ConfigurationDescriptor::new(&desc).unwrap(), device).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        for headerless in [false, true] {
            let peer = Replay::fragmented(&net_handshake(headerless));
            assert_eq!(
                UsbSession::handshake(device, Box::new(peer), deadline).is_ok(),
                !headerless
            );
        }
        let mut calls = vec![];
        let pair = initialize(device, &ports, |req, len| {
            calls.push((req, len));
            Ok(match req {
                3 => vec![2, 0, 0, 1, 2, 2],
                1 => vec![1, 0],
                _ => panic!(),
            })
        })
        .unwrap();
        assert_eq!(calls, [(3, 6), (1, 2)]);
        assert_eq!(pair, Some((0x82, 2)));
        for bad in [vec![2, 0, 2, 1, 2, 2], vec![2, 0, 0, 1, 2, 1], vec![2, 0]] {
            assert!(
                initialize(device, &ports, |req, _| {
                    assert_eq!(req, 3);
                    Ok(bad.clone())
                })
                .is_err()
            );
        }
    }
    #[test]
    fn filters_before_opening_or_claiming() {
        assert_eq!(profile(0x0830, 3), Some(Profile::Standard));
        assert_eq!(profile(0x054c, 0x0144), Some(Profile::Standard));
        assert_eq!(profile(0x0830, 0x61), Some(Profile::RepeatedInfo));
        assert_eq!(profile(0x054c, 0x016a), None);
        assert_eq!(profile(0x1234, 3), None);
        assert!(unique([1, 2].into_iter()).is_err());
        assert_eq!(unique([1].into_iter()).unwrap(), Some(1));
        assert!(inspect(&[&[0x81, 1], &[0x82, 2]]).is_err());
        assert!(inspect(&[&[0x81, 0x81, 1]]).is_err());
        assert!(inspect(&[&[0x81], &[2]]).is_err());
        let mut storage = config(&[&[0x81, 1]]);
        storage[14] = 8;
        assert!(
            Ports::inspect(
                ConfigurationDescriptor::new(&storage).unwrap(),
                Profile::Standard
            )
            .is_err()
        );
    }

    #[test]
    fn selects_only_the_declared_sync_pair() {
        let ports = inspect(&[&[0x81, 0x82, 2, 3]]).unwrap();
        let mut info = [0u8; 20];
        info[0] = 2;
        info[12..16].copy_from_slice(b"cnys");
        info[16] = 2;
        assert_eq!(ports.select(&info).unwrap(), (0x82, 2));
        info[1] = 1;
        info[17] = 0x13;
        assert_eq!(ports.select(&info).unwrap(), (0x81, 3));
        for len in 0..20 {
            assert!(ports.select(&info[..len]).is_err());
        }
        for bad in [0, 0x31, 0x11, 0x42] {
            info[17] = bad;
            assert!(ports.select(&info).is_err());
        }
        info[17] = 0x13;
        info[4..8].copy_from_slice(b"cnys");
        assert!(ports.select(&info).is_err());
        info[0] = 3;
        assert!(ports.select(&info).is_err());
    }

    #[test]
    fn usb_fault_explains_recovery() {
        let error = transfer_error(TransferError::Fault);
        assert!(error.to_string().contains("reconnect"));
        assert!(
            error
                .to_string()
                .contains(&TransferError::Fault.to_string())
        );
    }

    #[test]
    fn tx_waits_for_hotsync_before_selecting_bulk_endpoints() {
        let ports = inspect(&[&[0x81, 2, 0x86, 7]]).unwrap();
        let charging = initialize(Profile::RepeatedInfo, &ports, |_, _| {
            Ok(b"\x01\x01\0\0Grhc\0\x67\0\0".to_vec())
        });
        assert_eq!(charging.unwrap(), None);
        let switching = initialize(Profile::RepeatedInfo, &ports, |_, _| {
            Err(io::ErrorKind::WouldBlock.into())
        });
        assert_eq!(switching.unwrap(), None);
        let sync = initialize(Profile::RepeatedInfo, &ports, |_, _| {
            Ok(b"\x01\x01\0\0cnys\0\x67\0\0".to_vec())
        });
        assert_eq!(sync.unwrap(), Some((0x86, 7)));
    }

    #[test]
    fn initialization_checks_each_control_response() {
        let ports = inspect(&[&[0x81, 1, 0x82, 2]]).unwrap();
        for (profile, expected) in [
            (Profile::Standard, vec![(4, 20), (1, 2)]),
            (Profile::RepeatedInfo, vec![(4, 20); 3]),
        ] {
            let mut calls = Vec::new();
            let result = initialize(profile, &ports, |request, length| {
                calls.push((request, length));
                Ok(if request == 4 {
                    b"\x01\0\0\0cnys\x01\0\0\0".to_vec()
                } else {
                    vec![0, 0]
                })
            })
            .unwrap();
            assert_eq!(result, Some((0x81, 1)));
            assert_eq!(calls, expected);
        }
        let mut count = 0;
        assert!(
            initialize(Profile::RepeatedInfo, &ports, |_, _| {
                count += 1;
                let mut reply = b"\x01\0\0\0cnys\x01\0\0\0".to_vec();
                reply[8] = count;
                Ok(reply)
            })
            .is_err()
        );
    }
}
