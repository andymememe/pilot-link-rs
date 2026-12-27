use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime},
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
                if data.len() > 255 {
                    response.extend([0xa0, 0]);
                    response.extend((data.len() as u16).to_be_bytes())
                } else {
                    response.extend([32, data.len() as u8])
                }
                response.extend(data)
            }
            _ => {}
        }
        self.send(self.1, &response);
        self.1 += 1;
    }
    fn page(&mut self, cursor: u32, size: u32, next: u32, items: &[(u32, String)]) {
        let mut body = next.to_be_bytes().to_vec();
        body.extend((items.len() as u32).to_be_bytes());
        for (attr, name) in items {
            body.extend(attr.to_be_bytes());
            body.extend(name.as_bytes());
            body.push(0);
            if body.len() % 2 != 0 {
                body.push(42)
            }
        }
        self.page_reply(cursor, size, Ok(&body));
    }
    fn page_reply(&mut self, cursor: u32, size: u32, reply: Result<&[u8], u16>) {
        self.call(
            0x51,
            &[7u32.to_be_bytes(), cursor.to_be_bytes(), size.to_be_bytes()].concat(),
            reply,
        );
    }
}

#[test]
fn vfs_cli() {
    let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "pilot-vfs-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let sample: Vec<u8> = (0..131073).map(|i| i as u8).collect();
    let pages: Vec<_> = (0..1536).map(|i| (32, format!("F{i:04}.TXT"))).collect();
    for case in [
        "none",
        "unsupported",
        "volumes",
        "root",
        "palm",
        "empty",
        "empty-status",
        "page-error",
        "pages",
        "retry",
        "changed",
        "stalled",
        "limit",
        "zero",
        "sample",
        "missing",
        "close",
        "short",
        "timeout",
        "reconnect",
    ] {
        let path = match case {
            "none" | "unsupported" | "volumes" => "/",
            "root" => "/SmallCard",
            "empty" | "empty-status" => "/SmallCard/PALM/EMPTY",
            "pages" | "page-error" | "retry" | "changed" | "stalled" | "limit" => {
                "/SmallCard/PALM/PAGES"
            }
            _ => "/SmallCard/PALM",
        };
        let fetch = matches!(
            case,
            "zero" | "sample" | "missing" | "close" | "short" | "timeout"
        );
        let name = if case == "zero" {
            "ZERO.BIN"
        } else {
            "SAMPLE.BIN"
        };
        let dir = root.join(case);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_pilot-link"));
        cmd.arg(if fetch { "fetch" } else { "list" }).args([
            "--port",
            "net:127.0.0.1",
            "--timeout-secs",
            "2",
            "-D",
            path,
        ]);
        if fetch {
            cmd.args(["--name", name, "--output"]).arg(&dir);
        }
        drop(TcpListener::bind(ADDR).expect("VFS test needs free loopback port 14238"));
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
        if matches!(case, "none" | "unsupported") {
            p.call(0x55, &[], Err(if case == "none" { 0x290d } else { 2 }));
        } else {
            p.call(0x55, &[], Ok(&[0, 1, 0, 9]));
            p.call(0x56, &[0, 9], Ok(&[0; 28]));
            p.call(0x57, &[0, 9], Ok(b"SmallCard\0"));
        }
        if path != "/" {
            let mut open = vec![0, 9, 0, 2];
            let inner = path.strip_prefix("/SmallCard").unwrap();
            open.extend(if inner.is_empty() {
                b"/"
            } else {
                inner.as_bytes()
            });
            if fetch {
                open.push(b'/');
                open.extend(name.as_bytes());
            }
            open.push(0);
            let h = 7u32.to_be_bytes();
            if case == "missing" {
                p.call(0x44, &open, Err(5))
            } else {
                p.call(0x44, &open, Ok(&h));
                if fetch {
                    p.call(0x4c, &h, Ok(&32u32.to_be_bytes()));
                    let size: u32 = match case {
                        "zero" | "close" => 0,
                        "short" | "timeout" => 131074,
                        _ => 131073,
                    };
                    p.call(0x5c, &h, Ok(&size.to_be_bytes()));
                    for start in (0..size).step_by(65536) {
                        let n = (size - start).min(65536);
                        let id = p.1;
                        p.call(
                            0x47,
                            &[h, n.to_be_bytes()].concat(),
                            Ok(&if case == "short" && n == 2 { 1u32 } else { n }.to_be_bytes()),
                        );
                        if n == 2 {
                            break;
                        }
                        for chunk in sample[start as usize..(start + n) as usize].chunks(1024) {
                            p.send(id, chunk);
                            p.1 += 1;
                        }
                    }
                } else {
                    match case {
                        "pages" => {
                            p.page(0, 0x4108, 7, &pages[..900]);
                            p.page(7, 0x4108, u32::MAX, &pages[900..]);
                        }
                        "retry" | "changed" | "stalled" | "limit" => {
                            p.page(0, 0x4108, 0x94c0, &pages[..1188]);
                            p.page_reply(0x94c0, 0x4108, Err(4));
                            match case {
                                "retry" => p.page(0, 0x8210, u32::MAX, &pages),
                                "changed" => {
                                    let mut changed = pages.clone();
                                    changed[1187].0 = 16;
                                    p.page(0, 0x8210, u32::MAX, &changed);
                                }
                                "stalled" => p.page(0, 0x8210, u32::MAX, &pages[..1188]),
                                _ => {
                                    p.page(0, 0x8210, 8, &pages[..1300]);
                                    p.page_reply(8, 0x8210, Err(4));
                                    p.page(0, 65526, 9, &pages[..1400]);
                                    p.page_reply(9, 65526, Err(4));
                                }
                            }
                        }
                        "empty" => p.page(0, 0x4108, u32::MAX, &[]),
                        "empty-status" => p.page_reply(0, 0x4108, Err(0x290d)),
                        "page-error" => {
                            p.page(0, 0x4108, 7, &pages[..1]);
                            p.page_reply(7, 0x4108, Err(0x290d));
                        }
                        "root" => p.page(0, 0x4108, u32::MAX, &[(16, "PALM".into())]),
                        _ => p.page(
                            0,
                            0x4108,
                            u32::MAX,
                            &[(16, "PAGES".into()), (32, "SAMPLE.BIN".into())],
                        ),
                    }
                }
                if !matches!(case, "short" | "timeout") {
                    p.call(0x45, &h, if case == "close" { Err(5) } else { Ok(&[]) })
                }
            }
        }
        if !matches!(case, "short" | "timeout") {
            p.call(0x2f, &[0, 0], Ok(&[]))
        }
        if case != "timeout" {
            p.0.shutdown(std::net::Shutdown::Write).unwrap();
        }
        let output = child.wait_with_output().unwrap();
        let ok = !matches!(
            case,
            "unsupported"
                | "page-error"
                | "changed"
                | "stalled"
                | "limit"
                | "missing"
                | "close"
                | "short"
                | "timeout"
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.success(), ok, "{case} {stderr}");
        if fetch {
            assert_eq!(dir.join(".incomplete").exists(), !ok);
            if matches!(case, "short" | "timeout") {
                assert_eq!(fs::read(dir.join(name)).unwrap(), &sample[..131072]);
                let mut buf = [0; 1];
                assert_eq!(
                    p.0.read(&mut buf).unwrap(),
                    0,
                    "no cleanup after lost framing"
                );
            }
            assert_eq!(stdout.contains("Saved"), ok);
            if ok {
                assert_eq!(
                    fs::read(dir.join(name)).unwrap(),
                    if case == "zero" { &[][..] } else { &sample }
                );
                let conflict = cmd.output().unwrap();
                assert!(!conflict.status.success());
                assert_eq!(
                    fs::read(dir.join(name)).unwrap(),
                    if case == "zero" { &[][..] } else { &sample }
                );
            }
        } else {
            match case {
                "none" => assert_eq!(stdout.trim(), "No volumes"),
                "unsupported" => assert!(stderr.contains("VFS not supported")),
                "volumes" => assert_eq!(stdout.trim(), "Volume /SmallCard"),
                "empty" | "empty-status" => assert_eq!(stdout.trim(), "Empty directory"),
                "page-error" => {
                    assert!(stdout.is_empty());
                    assert!(stderr.contains("0x290d"));
                }
                "root" => assert_eq!(stdout.trim(), "Directory PALM"),
                "changed" | "stalled" | "limit" => {
                    assert!(stdout.is_empty());
                    assert!(
                        stderr.contains(match case {
                            "changed" => "directory changed",
                            "stalled" => "no progress",
                            _ => "0x0004",
                        }),
                        "{stderr}"
                    );
                }
                "pages" | "retry" => assert!(
                    stdout
                        .lines()
                        .eq(pages.iter().map(|(_, name)| format!("File {name}")))
                ),
                _ => assert_eq!(
                    stdout.lines().collect::<Vec<_>>(),
                    ["Directory PAGES", "File SAMPLE.BIN"]
                ),
            }
        }
        eprintln!("{case}: {}", output.status);
    }
    fs::remove_dir_all(root).unwrap();
}
