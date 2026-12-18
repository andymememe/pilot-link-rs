//! Read-only Palm OS HotSync over a paired classic Bluetooth RFCOMM connection.

use std::{
    io::{self, Read, Write},
    str::FromStr,
    time::{Duration, Instant},
};

use super::{
    cmp,
    serial::{Link, deadline_after, remaining},
};

const HOTSYNC_CHANNEL: u16 = 22;
const SERVICE_UUID: u128 = 0xd80cf9ea_134c_11d5_83ce_0030657c543c;
const SERVICE_NAME: &str = "PalmOS HotSync";

/// A remote Bluetooth device address in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Address([u8; 6]);

impl FromStr for Address {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        const INVALID: &str = "Bluetooth requires a device address in AA:BB:CC:DD:EE:FF form";
        let mut parts = value.split(':');
        let mut octets = [0; 6];
        for octet in &mut octets {
            let part = parts.next().filter(|part| part.len() == 2).ok_or(INVALID)?;
            if !part.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err(INVALID);
            }
            *octet = u8::from_str_radix(part, 16).map_err(|_| INVALID)?;
        }
        if parts.next().is_some() || octets == [0; 6] || octets == [255; 6] {
            return Err(INVALID);
        }
        Ok(Self(octets))
    }
}

/// An established Bluetooth HotSync session for one read-only DLP operation.
pub struct BluetoothSession {
    pub(super) link: Link,
}

impl BluetoothSession {
    /// Publish a one-session HotSync service and wait for the specified paired Palm.
    pub fn accept(peer: Address, timeout: Duration) -> io::Result<Self> {
        let deadline = deadline_after(timeout)?;
        let mut link = Link::bluetooth(Stream(platform::accept(peer, deadline)?));
        cmp::accept(&mut link, u32::MAX, deadline).map_err(|error| {
            io::Error::new(error.kind(), format!("Bluetooth CMP handshake: {error}"))
        })?;
        Ok(Self { link })
    }
}

pub(super) struct Stream(platform::Carrier);

impl Stream {
    pub(super) fn read(&mut self, bytes: &mut [u8], deadline: Instant) -> io::Result<usize> {
        self.0.set_read_timeout(Some(remaining(deadline)?))?;
        match self.0.read(bytes).map_err(translate_timeout)? {
            0 if !bytes.is_empty() => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Bluetooth peer disconnected",
            )),
            read => Ok(read),
        }
    }

    pub(super) fn send(&mut self, mut bytes: &[u8], deadline: Instant) -> io::Result<()> {
        while !bytes.is_empty() {
            self.0.set_write_timeout(Some(remaining(deadline)?))?;
            match self.0.write(bytes).map_err(translate_timeout) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(written) => bytes = &bytes[written..],
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}

fn translate_timeout(error: io::Error) -> io::Error {
    if error.kind() == io::ErrorKind::WouldBlock {
        io::ErrorKind::TimedOut.into()
    } else {
        error
    }
}

fn paired_required() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "Bluetooth requires the specified device to be paired first",
    )
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{
        mem::size_of,
        net::TcpStream,
        ops::{Deref, DerefMut},
        os::windows::io::{FromRawSocket, OwnedSocket},
    };
    use windows_sys::{
        Win32::{Devices::Bluetooth::*, Networking::WinSock::*},
        core::GUID,
    };

    pub(super) struct Carrier(TcpStream, Winsock);

    impl Deref for Carrier {
        type Target = TcpStream;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl DerefMut for Carrier {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    struct Winsock;

    impl Winsock {
        fn start() -> io::Result<Self> {
            let mut data = WSADATA::default();
            // WSAStartup initializes one process reference, released by Drop.
            let code = unsafe { WSAStartup(0x0202, &mut data) };
            if code == 0 {
                Ok(Self)
            } else {
                Err(io::Error::from_raw_os_error(code))
            }
        }
    }

    impl Drop for Winsock {
        fn drop(&mut self) {
            unsafe { WSACleanup() };
        }
    }

    struct Service(SOCKADDR_BTH, bool);

    impl Service {
        fn change(&self, operation: WSAESETSERVICEOP) -> io::Result<()> {
            let mut address = self.0;
            let mut uuid = GUID::from_u128(SERVICE_UUID);
            let mut name: Vec<u16> = SERVICE_NAME.encode_utf16().chain([0]).collect();
            let mut endpoint = CSADDR_INFO {
                LocalAddr: SOCKET_ADDRESS {
                    lpSockaddr: (&mut address as *mut SOCKADDR_BTH).cast(),
                    iSockaddrLength: size_of::<SOCKADDR_BTH>() as i32,
                },
                iSocketType: SOCK_STREAM,
                iProtocol: BTHPROTO_RFCOMM as i32,
                ..Default::default()
            };
            let query = WSAQUERYSETW {
                dwSize: size_of::<WSAQUERYSETW>() as u32,
                lpszServiceInstanceName: name.as_mut_ptr(),
                lpServiceClassId: &mut uuid,
                dwNameSpace: NS_BTH,
                dwNumberOfCsAddrs: 1,
                lpcsaBuffer: &mut endpoint,
                ..Default::default()
            };
            // All fields referenced by the query live through this synchronous call.
            check(unsafe { WSASetServiceW(&query, operation, 0) })
        }

        fn unregister(&mut self) -> io::Result<()> {
            self.change(RNRSERVICE_DELETE)?;
            self.1 = false;
            Ok(())
        }
    }

    impl Drop for Service {
        fn drop(&mut self) {
            if self.1 {
                let _ = self.unregister();
            }
        }
    }

    pub(super) fn accept(peer: Address, deadline: Instant) -> io::Result<Carrier> {
        let [a, b, c, d, e, f] = peer.0;
        let peer = u64::from_be_bytes([0, 0, a, b, c, d, e, f]);
        if !paired(peer) {
            return Err(paired_required());
        }
        let winsock = Winsock::start()?;
        let mut local = SOCKADDR_BTH {
            addressFamily: AF_BTH,
            port: HOTSYNC_CHANNEL.into(),
            ..Default::default()
        };
        // Socket calls below use the matching packed Windows Bluetooth address type.
        let listener = unsafe { socket(i32::from(AF_BTH), SOCK_STREAM, BTHPROTO_RFCOMM as i32) };
        if listener == INVALID_SOCKET {
            return Err(socket_error());
        }
        let _listener = unsafe { OwnedSocket::from_raw_socket(listener as _) };
        let enabled = 1u32;
        for option in [SO_BTH_AUTHENTICATE, SO_BTH_ENCRYPT] {
            check(unsafe {
                setsockopt(
                    listener,
                    SOL_RFCOMM as i32,
                    option as i32,
                    (&enabled as *const u32).cast(),
                    size_of::<u32>() as i32,
                )
            })?;
        }
        let mut addr_len = size_of::<SOCKADDR_BTH>() as i32;
        check(unsafe { bind(listener, (&local as *const SOCKADDR_BTH).cast(), addr_len) })?;
        check(unsafe { listen(listener, 1) })?;
        check(unsafe {
            getsockname(
                listener,
                (&mut local as *mut SOCKADDR_BTH).cast(),
                &mut addr_len,
            )
        })?;
        let mut service = Service(local, false);
        service.change(RNRSERVICE_REGISTER).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("register Bluetooth SDP service: {error}"),
            )
        })?;
        service.1 = true;
        let accepted = accept_peer(listener, peer, deadline);
        service.unregister().map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("unregister Bluetooth SDP service: {error}"),
            )
        })?;
        Ok(Carrier(accepted?, winsock))
    }

    fn accept_peer(listener: SOCKET, peer: u64, deadline: Instant) -> io::Result<TcpStream> {
        set_nonblocking(listener, true)?;
        loop {
            let left = remaining(deadline)?.min(Duration::from_secs(1));
            let timeout = TIMEVAL {
                tv_sec: left.as_secs() as i32,
                tv_usec: left.subsec_micros() as i32,
            };
            let mut readers = FD_SET {
                fd_count: 1,
                ..Default::default()
            };
            readers.fd_array[0] = listener;
            let ready = unsafe {
                select(
                    0,
                    &mut readers,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    &timeout,
                )
            };
            check(ready)?;
            if ready == 0 {
                continue;
            }
            let mut remote = SOCKADDR_BTH::default();
            let mut length = size_of::<SOCKADDR_BTH>() as i32;
            let socket = unsafe { accept_socket(listener, &mut remote, &mut length) };
            if socket == INVALID_SOCKET {
                let error = socket_error();
                if error.kind() == io::ErrorKind::WouldBlock {
                    continue;
                }
                return Err(error);
            }
            // TcpStream owns the Winsock socket and uses only transport-neutral I/O and timeouts.
            let stream = unsafe { TcpStream::from_raw_socket(socket as _) };
            if length == size_of::<SOCKADDR_BTH>() as i32 && remote.btAddr == peer && paired(peer) {
                set_nonblocking(socket, false)?;
                return Ok(stream);
            }
        }
    }

    unsafe fn accept_socket(listener: SOCKET, addr: &mut SOCKADDR_BTH, len: &mut i32) -> SOCKET {
        unsafe {
            windows_sys::Win32::Networking::WinSock::accept(
                listener,
                (addr as *mut SOCKADDR_BTH).cast(),
                len,
            )
        }
    }

    fn set_nonblocking(socket: SOCKET, enabled: bool) -> io::Result<()> {
        let mut value = u32::from(enabled);
        check(unsafe { ioctlsocket(socket, FIONBIO, &mut value) })
    }

    fn paired(peer: u64) -> bool {
        let query = BLUETOOTH_DEVICE_SEARCH_PARAMS {
            dwSize: size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32,
            fReturnAuthenticated: 1,
            ..Default::default()
        };
        let mut device = BLUETOOTH_DEVICE_INFO {
            dwSize: size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
            ..Default::default()
        };
        let handle = unsafe { BluetoothFindFirstDevice(&query, &mut device) };
        if handle.is_null() {
            return false;
        }
        let matched = loop {
            if device.fAuthenticated != 0 && unsafe { device.Address.Anonymous.ullLong } == peer {
                break true;
            }
            if unsafe { BluetoothFindNextDevice(handle, &mut device) } == 0 {
                break false;
            }
        };
        unsafe { BluetoothFindDeviceClose(handle) };
        matched
    }

    fn socket_error() -> io::Error {
        io::Error::from_raw_os_error(unsafe { WSAGetLastError() })
    }

    fn check(result: i32) -> io::Result<()> {
        if result == SOCKET_ERROR {
            Err(socket_error())
        } else {
            Ok(())
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::{
        collections::HashMap,
        net::Shutdown,
        ops::{Deref, DerefMut},
        os::{fd::OwnedFd, unix::net::UnixStream},
        sync::mpsc::{self, SyncSender},
    };
    use zbus::{
        blocking::{Connection, Proxy, connection::Builder},
        fdo,
        message::Header,
        names::OwnedUniqueName,
        zvariant::{ObjectPath, OwnedObjectPath, Value},
    };

    const PROFILE_PATH: &str = "/org/pilot_link/HotSync";
    const BLUEZ: &str = "org.bluez";

    pub(super) struct Carrier(UnixStream, Connection);

    impl Deref for Carrier {
        type Target = UnixStream;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl DerefMut for Carrier {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for Carrier {
        fn drop(&mut self) {
            let _ = self.0.shutdown(Shutdown::Both);
            // The bus removes the profile when the connection is dropped, even if BlueZ exits.
            let _ = unregister(&self.1);
        }
    }

    struct Profile {
        owner: OwnedUniqueName,
        peer: OwnedObjectPath,
        accepted: Option<SyncSender<UnixStream>>,
        active: Option<UnixStream>,
    }

    impl Profile {
        fn authorize(&self, header: &Header<'_>, peer: Option<&ObjectPath<'_>>) -> fdo::Result<()> {
            if header
                .sender()
                .is_some_and(|sender| sender.as_str() == self.owner.as_str())
                && peer.is_none_or(|peer| peer.as_str() == self.peer.as_str())
            {
                Ok(())
            } else {
                Err(fdo::Error::AccessDenied(
                    "unexpected BlueZ sender or Bluetooth device".into(),
                ))
            }
        }

        fn disconnect(&mut self) {
            if let Some(stream) = self.active.take() {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
    }

    #[zbus::interface(name = "org.bluez.Profile1")]
    impl Profile {
        fn new_connection(
            &mut self,
            device: ObjectPath<'_>,
            fd: zbus::zvariant::OwnedFd,
            _properties: HashMap<String, zbus::zvariant::OwnedValue>,
            #[zbus(header)] header: Header<'_>,
        ) -> fdo::Result<()> {
            self.authorize(&header, Some(&device))?;
            let sender = self
                .accepted
                .take()
                .ok_or_else(|| fdo::Error::Failed("HotSync already has a peer".into()))?;
            let stream = UnixStream::from(OwnedFd::from(fd));
            // The FD is a connected RFCOMM stream from BlueZ, exposed with standard socket I/O.
            stream
                .set_nonblocking(false)
                .map_err(|error| fdo::Error::Failed(error.to_string()))?;
            let active = stream
                .try_clone()
                .map_err(|error| fdo::Error::Failed(error.to_string()))?;
            sender
                .try_send(stream)
                .map_err(|error| fdo::Error::Failed(error.to_string()))?;
            self.active = Some(active);
            Ok(())
        }

        fn request_disconnection(
            &mut self,
            device: ObjectPath<'_>,
            #[zbus(header)] header: Header<'_>,
        ) -> fdo::Result<()> {
            self.authorize(&header, Some(&device))?;
            self.disconnect();
            Ok(())
        }

        fn release(&mut self, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
            self.authorize(&header, None)?;
            self.accepted.take();
            self.disconnect();
            Ok(())
        }
    }

    pub(super) fn accept(peer: Address, deadline: Instant) -> io::Result<Carrier> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let connection = Builder::system()
            .map_err(bus_error)?
            .method_timeout(remaining(deadline)?.min(Duration::from_secs(5)))
            .build()
            .map_err(bus_error)?;
        let dbus = Proxy::new(
            &connection,
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
        )
        .map_err(bus_error)?;
        let owner: OwnedUniqueName = dbus.call("GetNameOwner", &(BLUEZ,)).map_err(bus_error)?;
        let manager = Proxy::new(
            &connection,
            owner.as_str(),
            "/",
            "org.freedesktop.DBus.ObjectManager",
        )
        .map_err(bus_error)?;
        let devices: fdo::ManagedObjects =
            manager.call("GetManagedObjects", &()).map_err(bus_error)?;
        let device = paired_device(peer, devices)?;
        connection
            .object_server()
            .at(
                PROFILE_PATH,
                Profile {
                    owner: owner.clone(),
                    peer: device,
                    accepted: Some(sender),
                    active: None,
                },
            )
            .map_err(bus_error)?;
        let manager = Proxy::new(
            &connection,
            owner.as_str(),
            "/org/bluez",
            "org.bluez.ProfileManager1",
        )
        .map_err(bus_error)?;
        let path = ObjectPath::try_from(PROFILE_PATH).expect("static D-Bus object path");
        let uuid = format!(
            "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
            SERVICE_UUID >> 96,
            (SERVICE_UUID >> 80) as u16,
            (SERVICE_UUID >> 64) as u16,
            (SERVICE_UUID >> 48) as u16,
            SERVICE_UUID & 0xffff_ffff_ffff
        );
        let options = HashMap::from([
            ("Name", Value::from(SERVICE_NAME)),
            ("Role", Value::from("server")),
            ("Channel", Value::from(HOTSYNC_CHANNEL)),
            ("RequireAuthentication", Value::from(true)),
        ]);
        remaining(deadline)?;
        manager
            .call::<_, _, ()>("RegisterProfile", &(path, uuid, options))
            .map_err(bus_error)?;
        let accepted = remaining(deadline).and_then(|left| {
            receiver.recv_timeout(left).map_err(|error| match error {
                mpsc::RecvTimeoutError::Timeout => io::Error::new(
                    io::ErrorKind::TimedOut,
                    "waiting for paired Bluetooth device",
                ),
                mpsc::RecvTimeoutError::Disconnected => io::Error::new(
                    io::ErrorKind::NotConnected,
                    "BlueZ released the HotSync profile",
                ),
            })
        });
        match accepted {
            Ok(stream) => Ok(Carrier(stream, connection)),
            Err(error) => {
                let _ = unregister(&connection);
                Err(error)
            }
        }
    }

    fn paired_device(peer: Address, devices: fdo::ManagedObjects) -> io::Result<OwnedObjectPath> {
        let mut matches = devices.into_iter().filter_map(|(path, interfaces)| {
            let device = interfaces.get("org.bluez.Device1")?;
            let paired = bool::try_from(device.get("Paired")?).ok()?;
            let address = <&str>::try_from(device.get("Address")?).ok()?;
            (paired && address.parse() == Ok(peer)).then_some(path)
        });
        let path = matches.next().ok_or_else(paired_required)?;
        if matches.next().is_some() {
            return Err(io::Error::other(
                "the paired Bluetooth device appears on multiple BlueZ adapters",
            ));
        }
        Ok(path)
    }

    fn unregister(connection: &Connection) -> zbus::Result<()> {
        let manager = Proxy::new(connection, BLUEZ, "/org/bluez", "org.bluez.ProfileManager1")?;
        let path = ObjectPath::try_from(PROFILE_PATH).expect("static D-Bus object path");
        manager.call("UnregisterProfile", &(path,))
    }

    fn bus_error(error: zbus::Error) -> io::Error {
        io::Error::other(format!("BlueZ Bluetooth profile: {error}"))
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod platform {
    use super::*;
    use std::{
        net::TcpStream,
        ops::{Deref, DerefMut},
    };

    pub(super) enum Carrier {}

    impl Deref for Carrier {
        type Target = TcpStream;
        fn deref(&self) -> &Self::Target {
            match *self {}
        }
    }

    impl DerefMut for Carrier {
        fn deref_mut(&mut self) -> &mut Self::Target {
            match *self {}
        }
    }

    pub(super) fn accept(_peer: Address, _deadline: Instant) -> io::Result<Carrier> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Bluetooth HotSync requires Windows or Linux BlueZ",
        ))
    }
}
