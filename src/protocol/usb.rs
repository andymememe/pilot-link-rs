//! One native Palm USB HotSync operation. No driver changes or device resets.
use std::{
    io, thread,
    time::{Duration, Instant},
};

use nusb::{
    DeviceInfo, Endpoint, MaybeFuture,
    descriptors::{ConfigurationDescriptor, TransferType},
    transfer::{Buffer, Bulk, ControlIn, ControlType, In, Out, Recipient, TransferError},
};

use super::serial::remaining;

fn invalid(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Profile {
    Standard,
    RepeatedInfo,
}

// Product IDs identify a USB protocol family, not a unique handheld model.
fn profile(vendor: u16, product: u16) -> Option<Profile> {
    match (vendor, product) {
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
    fn inspect(config: ConfigurationDescriptor<'_>) -> io::Result<Self> {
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
                if address & 0x70 != 0 || address & 15 == 0 || ep.max_packet_size() != 64 {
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
        let mut sync = entries.chunks_exact(8).filter(|e| &e[..4] == b"cnys");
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
) -> io::Result<(u8, u8)> {
    let pair = ports.select(&query(4, 20)?)?;
    match profile {
        Profile::RepeatedInfo => {
            for _ in 0..2 {
                if ports.select(&query(4, 20)?)? != pair {
                    return Err(invalid("USB HotSync endpoints changed"));
                }
            }
        }
        Profile::Standard => {
            if query(1, 2)?.len() != 2 {
                return Err(invalid("short USB bytes-available reply"));
            }
        }
    }
    Ok(pair)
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
        _ => error.into(),
    }
}

struct Endpoints {
    input: Endpoint<Bulk, In>,
    output: Endpoint<Bulk, Out>,
}

impl Endpoints {
    fn open(deadline: Instant) -> io::Result<Self> {
        let (info, profile) = wait_device(deadline)?;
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
        let ports = Ports::inspect(device.active_configuration().map_err(io::Error::other)?)?;
        let interface = device.claim_interface(ports.interface).wait().map_err(|e| io::Error::other(format!("claiming USB interface {} (check driver, permissions and competing software): {e}", ports.interface)))?;
        let (input, output) = initialize(profile, &ports, |request, length| {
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
                .map_err(transfer_error)
        })?;
        Ok(Self {
            input: interface.endpoint(input).map_err(io::Error::other)?,
            output: interface.endpoint(output).map_err(io::Error::other)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        Ports::inspect(ConfigurationDescriptor::new(&config(interfaces)).unwrap())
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
        assert!(Ports::inspect(ConfigurationDescriptor::new(&storage).unwrap()).is_err());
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
            assert_eq!(result, (0x81, 1));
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
