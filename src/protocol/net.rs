//! NET framing for TCP and native USB HotSync.
use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    thread,
    time::{Duration, Instant},
};

use super::serial::{deadline_after, remaining};

const PORT: u16 = 14238;
// Classic DLP item plus its response header, argument headers and metadata.
const MAX_REPLY: usize = 65535 + 1024;

enum Stream {
    Tcp(TcpStream),
    Usb(super::usb::Pipe),
    Closed,
}

pub struct NetSession {
    stream: Stream,
    transaction: u8,
}

impl NetSession {
    /// Remote TCP endpoint for diagnostics. This does not authenticate the Palm.
    pub fn peer_addr(&self) -> io::Result<std::net::SocketAddr> {
        match &self.stream {
            Stream::Tcp(stream) => stream.peer_addr(),
            _ => Err(io::ErrorKind::NotConnected.into()),
        }
    }

    /// Listen once on an explicit local interface. NetSync provides no authentication.
    pub fn accept(address: Ipv4Addr, timeout: Duration) -> io::Result<Self> {
        if !valid_address(address) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a local unicast IPv4 address",
            ));
        }
        let listener = TcpListener::bind((address, PORT))?;
        Self::listen(listener, deadline_after(timeout)?)
    }

    fn listen(listener: TcpListener, deadline: Instant) -> io::Result<Self> {
        listener.set_nonblocking(true)?;
        let (stream, peer) = loop {
            let wait = remaining(deadline)?;
            match listener.accept() {
                Ok(pair) => break pair,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(wait.min(Duration::from_millis(10)))
                }
                Err(e) => return Err(e),
            }
        };
        drop(listener);
        stream.set_nonblocking(false)?;
        stream.set_nodelay(true)?;
        let std::net::SocketAddr::V4(local) = stream.local_addr()? else {
            return Err(invalid("expected IPv4"));
        };
        let mut session = Self {
            stream: Stream::Tcp(stream),
            transaction: 0xff,
        };
        session
            .handshake(*local.ip(), deadline)
            .map_err(|e| io::Error::new(e.kind(), format!("peer {peer}: {e}")))?;
        session.transaction = 0;
        Ok(session)
    }

    pub(super) fn usb(
        pipe: super::usb::Pipe,
        transaction: u8,
        deadline: Instant,
    ) -> io::Result<Self> {
        let mut session = Self {
            stream: Stream::Usb(pipe),
            transaction,
        };
        session.handshake(Ipv4Addr::UNSPECIFIED, deadline)?;
        session.transaction = 0;
        Ok(session)
    }

    fn handshake(&mut self, local: Ipv4Addr, deadline: Instant) -> io::Result<()> {
        self.expect(22, &[0x90, 1], deadline)?;
        // NET v1 greeting and confirmation. Lengths exclude the 14-byte prefix.
        let mut hello = [0; 50];
        hello[0..2].copy_from_slice(&[0x12, 1]);
        hello[9] = 0x20;
        hello[13] = 36;
        hello[14..18].fill(0xff);
        hello[18..22].copy_from_slice(&[60, 0, 60, 0]);
        hello[30..34].copy_from_slice(&local.octets());
        hello[34..36].copy_from_slice(&[4, 39]);
        self.send(&hello, deadline)?;
        self.expect(50, &[0x92, 1], deadline)?;
        let mut confirm = [0; 46];
        confirm[..18].copy_from_slice(&hello[..18]);
        confirm[0] = 0x13;
        confirm[13] = 32;
        confirm[18..22].copy_from_slice(&[0, 60, 0, 60]);
        confirm[29] = 1;
        self.send(&confirm, deadline)?;
        self.expect(8, &[0x93, 0], deadline)
    }

    fn expect(&mut self, size: usize, prefix: &[u8], deadline: Instant) -> io::Result<()> {
        let frame = self.receive(size, deadline)?;
        if frame.len() != size || !frame.starts_with(prefix) {
            return Err(invalid("unexpected NET handshake message"));
        }
        Ok(())
    }

    pub(super) fn request(&mut self, data: &[u8], deadline: Instant) -> io::Result<Vec<u8>> {
        let result = self.exchange(data, deadline);
        // DLP may attempt CloseDB during cleanup. Never send another request
        // after a partial frame or transaction mismatch.
        if result.is_err() {
            self.stream = Stream::Closed;
            return result;
        }
        result
    }

    fn exchange(&mut self, data: &[u8], deadline: Instant) -> io::Result<Vec<u8>> {
        self.send(data, deadline)?;
        let mut reply = self.receive(MAX_REPLY, deadline)?;
        let mut frames = 1;
        if let Some(mut left) = super::dlp::file_count(data, &reply)? {
            while left > 0 {
                let chunk = self.receive(left, deadline)?;
                left -= chunk.len();
                reply.extend(chunk);
                frames += 1;
            }
        }
        self.transaction = ((self.transaction as usize + frames - 1) % 254 + 1) as u8;
        Ok(reply)
    }

    fn send(&mut self, data: &[u8], deadline: Instant) -> io::Result<()> {
        let mut header = [1, self.transaction, 0, 0, 0, 0];
        header[2..].copy_from_slice(&(data.len() as u32).to_be_bytes());
        let stream = match &mut self.stream {
            Stream::Usb(pipe) => return pipe.send(&[&header[..], data].concat(), deadline),
            Stream::Tcp(stream) => stream,
            Stream::Closed => return Err(io::ErrorKind::NotConnected.into()),
        };
        for mut bytes in [&header[..], data] {
            while !bytes.is_empty() {
                stream.set_write_timeout(Some(remaining(deadline)?))?;
                let n = stream.write(bytes)?;
                if n == 0 {
                    return Err(io::ErrorKind::WriteZero.into());
                }
                bytes = &bytes[n..];
            }
        }
        Ok(())
    }

    fn receive(&mut self, limit: usize, deadline: Instant) -> io::Result<Vec<u8>> {
        loop {
            let mut header = [0; 6];
            self.read(&mut header, deadline)?;
            let len = u32::from_be_bytes(header[2..].try_into().unwrap()) as usize;
            if header[0] == 2 && len == 0 {
                continue; // Keepalives do not renew the deadline.
            }
            if header[0] != 1 || header[1] != self.transaction {
                return Err(invalid("unexpected NET type or transaction"));
            }
            if len == 0 || len > limit {
                return Err(invalid("invalid NET length"));
            }
            let mut data = vec![0; len];
            self.read(&mut data, deadline)?;
            return Ok(data);
        }
    }

    fn read(&mut self, mut bytes: &mut [u8], deadline: Instant) -> io::Result<()> {
        while !bytes.is_empty() {
            let n = match &mut self.stream {
                Stream::Usb(pipe) => pipe.read(bytes, deadline)?,
                Stream::Tcp(stream) => {
                    stream.set_read_timeout(Some(remaining(deadline)?))?;
                    stream.read(bytes)?
                }
                Stream::Closed => return Err(io::ErrorKind::NotConnected.into()),
            };
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            bytes = &mut bytes[n..];
        }
        Ok(())
    }
}

pub fn valid_address(ip: Ipv4Addr) -> bool {
    ip.octets()[0] != 0 && ip.octets()[0] < 224
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair() -> (TcpListener, TcpStream) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let peer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        (listener, peer)
    }

    fn frame(id: u8, data: &[u8]) -> Vec<u8> {
        let mut bytes = vec![1, id, 0, 0, 0, data.len() as u8];
        bytes.extend_from_slice(data);
        bytes
    }

    #[test]
    fn vfs_counts_data_frames_and_rejects_bad_reads() {
        for (id, frames, next) in [
            (9, 64, 0x4a),
            (0x4a, 64, 0x8b),
            (0x8b, 1, 0x8d),
            (254, 2, 3),
        ] {
            let (listener, mut peer) = pair();
            let mut session = NetSession {
                stream: Stream::Tcp(listener.accept().unwrap().0),
                transaction: id,
            };
            peer.write_all(&frame(id, &[0xc7, 1, 0, 0, 32, 4, 0, 0, 0, frames]))
                .unwrap();
            for _ in 0..frames {
                peer.write_all(&frame(id, &[42])).unwrap();
            }
            let reply = session
                .request(
                    &[0x47, 1, 32, 8, 0, 0, 0, 1, 0, 0, 0, 64],
                    Instant::now() + Duration::from_secs(2),
                )
                .unwrap();
            assert_eq!(&reply[10..], vec![42; frames as usize]);
            assert_eq!(session.transaction, next);
        }
        for (count, id, body) in [
            (0, 1, &[1][..]),
            (3, 1, &[1]),
            (1, 2, &[1]),
            (1, 1, &[1, 2]),
            (1, 1, &[]),
        ] {
            let (listener, mut peer) = pair();
            let mut session = NetSession {
                stream: Stream::Tcp(listener.accept().unwrap().0),
                transaction: 1,
            };
            peer.write_all(&frame(1, &[0xc7, 1, 0, 0, 32, 4, 0, 0, 0, count]))
                .unwrap();
            peer.write_all(&frame(id, body)).unwrap();
            assert!(
                session
                    .request(
                        &[0x47, 1, 32, 8, 0, 0, 0, 1, 0, 0, 0, 2],
                        Instant::now() + Duration::from_secs(2)
                    )
                    .is_err()
            );
            assert!(matches!(session.stream, Stream::Closed));
        }
    }

    #[test]
    fn handshake_and_commands_share_one_stream() {
        let (listener, mut peer) = pair();
        let client = thread::spawn(move || {
            for (size, tag, reply) in [(22, 0x90, 50), (50, 0x92, 46), (8, 0x93, 0)] {
                let mut body = vec![0; size];
                body[0] = tag;
                body[1] = u8::from(tag != 0x93);
                let packet = frame(255, &body);
                peer.write_all(&packet[..3]).unwrap();
                peer.write_all(&packet[3..]).unwrap();
                if reply > 0 {
                    let mut buf = vec![0; 6 + reply];
                    peer.read_exact(&mut buf).unwrap();
                    assert_eq!(&buf[..6], &[1, 255, 0, 0, 0, reply as u8]);
                    assert_eq!(buf[6], if reply == 50 { 0x12 } else { 0x13 });
                }
            }
            for id in [0, 1, 254, 1] {
                let mut request = [0; 8];
                peer.read_exact(&mut request).unwrap();
                assert_eq!(request.as_slice(), frame(id, &[0x2e, 0]));
                let mut response = vec![2, 0xff, 0, 0, 0, 0];
                response.extend(frame(id, &[0xae, 0, 0, 0]));
                peer.write_all(&response).unwrap();
            }
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut session = NetSession::listen(listener, deadline).unwrap();
        for i in 0..4 {
            if i == 2 {
                session.transaction = 254;
            }
            assert_eq!(
                session.request(&[0x2e, 0], deadline).unwrap(),
                [0xae, 0, 0, 0]
            );
        }
        client.join().unwrap();
    }

    #[test]
    fn mismatched_reply_closes_the_stream_before_cleanup() {
        let (listener, mut peer) = pair();
        let mut session = NetSession {
            stream: Stream::Tcp(listener.accept().unwrap().0),
            transaction: 3,
        };
        // A mismatched header alone must abort, without waiting for payload.
        peer.write_all(&[1, 4, 0, 0, 0, 4]).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        let err = session.request(&[0x2e, 0], deadline).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(session.request(&[0x19, 0], deadline).is_err());
        let mut sent = Vec::new();
        peer.read_to_end(&mut sent).unwrap();
        assert_eq!(sent, frame(3, &[0x2e, 0]));
    }

    #[test]
    fn rejects_invalid_frames_before_allocating_or_reading_payload() {
        for bytes in [
            vec![1, 255, 255, 255, 255, 255],
            vec![1, 0, 0, 0, 0, 22],
            vec![2, 255, 0, 0, 0, 1],
            vec![1, 255, 0, 0, 0, 0],
            frame(255, &[0; 22]),
        ] {
            let (listener, mut peer) = pair();
            peer.write_all(&bytes).unwrap();
            drop(peer);
            let result = NetSession::listen(listener, Instant::now() + Duration::from_secs(2));
            assert_eq!(result.err().unwrap().kind(), io::ErrorKind::InvalidData);
        }
    }

    #[test]
    fn truncated_and_idle_peers_cannot_hold_listener() {
        let (listener, mut peer) = pair();
        let addr = listener.local_addr().unwrap();
        peer.write_all(&[1, 255, 0, 0, 0, 22, 0x90]).unwrap();
        peer.shutdown(std::net::Shutdown::Write).unwrap();
        let result = NetSession::listen(listener, Instant::now() + Duration::from_secs(2));
        assert_eq!(result.err().unwrap().kind(), io::ErrorKind::UnexpectedEof);
        drop(peer);
        let listener = TcpListener::bind(addr).unwrap();
        let result = NetSession::listen(listener, Instant::now() + Duration::from_millis(30));
        assert_eq!(result.err().unwrap().kind(), io::ErrorKind::TimedOut);
        let (listener, mut peer) = pair();
        peer.write_all(&[2, 0, 0, 0, 0, 0]).unwrap();
        let result = NetSession::listen(listener, Instant::now() + Duration::from_millis(50));
        assert!(matches!(
            result.err().unwrap().kind(),
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
        ));
    }
}
