use pilot_link::palm_file::MAX_FILE_SIZE;
use std::{fs, path::PathBuf, process::Command};

struct Fixture(PathBuf);

impl Fixture {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pilot-memos-{}-{label}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn run(&self, args: &[&str], code: i32) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_pilot-link"))
            .current_dir(&self.0)
            .arg("memos")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
        assert_eq!(out.stderr.is_empty(), code == 0);
        assert!(!String::from_utf8_lossy(&out.stderr).contains("sensitive"));
        if code != 0 {
            assert!(out.stdout.is_empty());
        }
        String::from_utf8(out.stdout).unwrap()
    }

    fn check(&self, bytes: &[u8], code: i32) -> String {
        let path = self.0.join("test file");
        fs::write(&path, bytes).unwrap();
        let output = self.run(&["-f", "test file"], code);
        assert_eq!(fs::read(path).unwrap(), bytes);
        assert_eq!(fs::read_dir(&self.0).unwrap().count(), 1);
        output
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let path = self.0.join("test file");
        if path.exists() {
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(&self.0).unwrap();
    }
}

fn pdb(records: &[(u8, &[u8])]) -> Vec<u8> {
    let app = 80 + 8 * records.len();
    let mut bytes = vec![0; app + 280];
    bytes[..6].copy_from_slice(b"MemoDB");
    bytes[52..56].copy_from_slice(&(app as u32).to_be_bytes());
    bytes[60..68].copy_from_slice(b"DATAmemo");
    bytes[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    for (cat, name) in [(0, "Unfiled"), (8, "Work"), (15, "Other")] {
        let start = app + 2 + cat * 16;
        bytes[start..start + name.len()].copy_from_slice(name.as_bytes());
    }
    for (i, &(attr, data)) in records.iter().enumerate() {
        let start = 78 + i * 8;
        let offset = bytes.len() as u32;
        bytes[start..start + 4].copy_from_slice(&offset.to_be_bytes());
        bytes[start + 4] = attr;
        bytes[start + 7] = (i + 1) as u8;
        bytes.extend_from_slice(data);
    }
    bytes
}

#[test]
fn ordered_messages() {
    let f = Fixture::new("valid");
    let bytes = pdb(&[
        (0, b"\0"),
        (8, b"Same\nLine\t2\n\0"),
        (0x1f, b"private\0"),
        (0x80, b"deleted\0"),
        (15, b"Same\nLine 3\0"),
        (0, b"123456789012345678901234567890123456789\0"),
        (0, b"1234567890123456789012345678901234567890\0"),
        (0, b"12345678901234567890123456789012345678901\0"),
    ]);
    let expected = [
        ("Unfiled", "", ""),
        ("Work", "Same", "Same\nLine\t2\n"),
        ("Other", "Same", "Same\nLine 3"),
        (
            "Unfiled",
            "123456789012345678901234567890123456789",
            "123456789012345678901234567890123456789",
        ),
        (
            "Unfiled",
            "1234567890123456789012345678901234567890...",
            "1234567890123456789012345678901234567890",
        ),
        (
            "Unfiled",
            "1234567890123456789012345678901234567890...",
            "12345678901234567890123456789012345678901",
        ),
    ];
    for output in [f.check(&bytes, 0), f.run(&["--file", "test file"], 0)] {
        let date = output
            .lines()
            .next()
            .unwrap()
            .strip_prefix("From Palm.Handheld ")
            .unwrap();
        assert_eq!(date.len(), 24);
        let messages: String = expected.iter().map(|(cat,title,body)| format!(
            "From Palm.Handheld {date}\nFrom: pilot-link memos (MemoDB) <Palm.Handheld@your.machine>\nReceived: {date}\nTo: You\nDate: {date}\nSubject: [{cat}] {title}\n\n{body}\n"
        )).collect();
        assert_eq!(output, messages);
    }
    assert_eq!(f.check(&pdb(&[]), 0), "");
    assert_eq!(f.check(&pdb(&[(0x10, b"\xff"), (0x8f, b"")]), 0), "");
}

#[test]
fn reject_before_output() {
    let f = Fixture::new("invalid");
    for bad in [
        b"sensitive".as_slice(),
        b"sensitive\0more\0",
        b"sensitive\xff\0",
        b"sensitive\r\0",
        b"",
        b"x\0\0",
    ] {
        f.check(&pdb(&[(0, b"first\0"), (8, bad)]), 1);
    }
    let valid = pdb(&[(0, b"first\0"), (8, b"sensitive\0")]);
    let work = 96 + 2 + 8 * 16;
    for i in [0, 60, 64, work] {
        let mut bad = valid.clone();
        bad[i] = b'\n';
        f.check(&bad, 1);
    }
    let mut bad = valid.clone();
    bad[work..work + 16].fill(b'A');
    f.check(&bad, 1);
    f.check(&valid[..79], 1);
    let mut short = pdb(&[(0, b"sensitive\0")]);
    short.drain(88 + 277..88 + 280);
    short[78..82].copy_from_slice(&(88u32 + 277).to_be_bytes());
    f.check(&short, 1);
    let mut resource = pdb(&[]);
    resource[33] = 1;
    f.check(&resource, 1);
}

#[test]
fn options_and_file_limits() {
    let f = Fixture::new("options");
    for args in [
        &[][..],
        &["-f"],
        &["--file", ""],
        &["-f", "--port"],
        &["-f", "x", "-f", "x"],
        &["-f", "x", "--port", "usb:"],
        &["x"],
        &["--port", "usb:"],
    ] {
        f.run(args, 2);
    }
    f.run(&["-f", "missing"], 1);
    f.run(&["-f", "."], 1);
    fs::File::create(f.0.join("test file"))
        .unwrap()
        .set_len(MAX_FILE_SIZE as u64 + 1)
        .unwrap();
    f.run(&["-f", "test file"], 1);
}
