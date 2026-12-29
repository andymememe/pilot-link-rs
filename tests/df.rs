use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const ADDR: &str = "127.0.0.1:14238";
struct Peer(TcpStream, u8);
impl Peer {
    fn send(&mut self, id: u8, data: &[u8]) {
        self.0.write_all(&[1, id]).unwrap();
        self.0
            .write_all(&(data.len() as u32).to_be_bytes())
            .unwrap();
        self.0.write_all(data).unwrap();
    }
    fn recv(&mut self) -> Vec<u8> {
        let mut header = [0; 6];
        self.0.read_exact(&mut header).unwrap();
        assert_eq!(&header[..2], &[1, self.1]);
        let n = u32::from_be_bytes(header[2..].try_into().unwrap());
        assert!(n <= 512);
        let mut data = vec![0; n as usize];
        self.0.read_exact(&mut data).unwrap();
        data
    }
    fn call(&mut self, cmd: u8, arg: &[u8], reply: Result<&[u8], u16>) {
        let mut req = vec![cmd, u8::from(!arg.is_empty())];
        if !arg.is_empty() {
            req.extend([32, arg.len() as u8]);
            req.extend(arg);
        }
        assert_eq!(self.recv(), req);
        let mut response = vec![cmd | 128, 0, 0, 0];
        match reply {
            Err(code) => response[2..].copy_from_slice(&code.to_be_bytes()),
            Ok(data) if !data.is_empty() => {
                response[1] = 1;
                response.extend([32, u8::try_from(data.len()).unwrap()]);
                response.extend(data)
            }
            _ => {}
        }
        self.send(self.1, &response);
        self.1 += 1;
    }
}

#[test]
fn df_cli() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_pilot-link"));
    cmd.args(["df", "--port", "net:127.0.0.1", "--timeout-secs", "2"]);
    for flag in ["--apply", "--vfsdir", "--max-baud"] {
        let out = Command::new(cmd.get_program())
            .args(cmd.get_args())
            .args([flag, "9600"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
    for case in ["ok", "zero", "unsupported", "disconnect", "finish"] {
        drop(TcpListener::bind(ADDR).expect("df test needs free loopback port 14238"));
        let mut child = cmd
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let start = Instant::now();
        let stream = loop {
            if let Ok(stream) = TcpStream::connect(ADDR) {
                break stream;
            }
            assert!(
                start.elapsed() < Duration::from_secs(5) && child.try_wait().unwrap().is_none(),
                "CLI not listening: {case}"
            );
            thread::sleep(Duration::from_millis(10));
        };
        stream.set_nodelay(true).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut p = Peer(stream, 255);
        for (tag, size) in [(0x90, 22), (0x92, 50), (0x93, 8)] {
            let mut msg = vec![0; size];
            msg[0] = tag;
            msg[1] = u8::from(tag != 0x93);
            p.send(255, &msg);
            if tag != 0x93 {
                assert_eq!(p.recv()[0], if tag == 0x90 { 0x12 } else { 0x13 })
            }
        }
        p.1 = 0;
        p.call(0x12, &[0, 1, 0, 4], Ok(&[0; 10]));
        p.call(0x2e, &[], Ok(&[]));
        let mut page = vec![0, 0, 0, 1, 26, 0, 0, 0];
        page.extend([0; 8]);
        page.extend(u32::MAX.to_be_bytes());
        let (ram, free) = if case == "zero" {
            (0u32, 0u32)
        } else {
            (u32::MAX, 1)
        };
        page.extend(ram.to_be_bytes());
        page.extend(free.to_be_bytes());
        page.extend([0, 0]);
        match case {
            "disconnect" => assert_eq!(p.recv(), [0x15, 1, 32, 2, 0, 0]),
            "unsupported" => p.call(0x15, &[0, 0], Err(2)),
            _ => {
                p.call(0x15, &[0, 0], Ok(&page));
                p.call(
                    0x2f,
                    &[0, 0],
                    if case == "finish" { Err(2) } else { Ok(&[]) },
                );
            }
        }
        drop(p);
        let out = child.wait_with_output().unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        if matches!(case, "ok" | "zero") {
            assert!(out.status.success(), "{stderr}");
            let expected = if case == "zero" {
                "RAM: 0 total, 0 used (N/A), 0 free\nROM + RAM: 4294967295 total, 4294967295 used"
            } else {
                "RAM: 4294967295 total, 4294967294 used (99%), 1 free\nROM + RAM: 8589934590 total, 8589934589 used"
            };
            assert_eq!(
                stdout,
                format!("Card 0 (bytes)\nROM: 4294967295\n{expected}\n")
            );
        } else {
            assert_eq!(out.status.code(), Some(1), "{case}: {stderr}");
            assert!(stdout.is_empty());
            assert!(
                stderr.contains(if case == "finish" {
                    "EndOfSync"
                } else {
                    "ReadStorageInfo"
                }),
                "{case}: {stderr}"
            );
        }
    }
}
