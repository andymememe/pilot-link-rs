use pilot_link::palm_file::MAX_FILE_SIZE;
use std::{fs, path::PathBuf, process::Command};

struct Fixture(PathBuf);

impl Fixture {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("pilot-file-{}-{label}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn run(&self, args: &[&str], code: i32) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_pilot-link"))
            .current_dir(&self.0)
            .arg("file")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
        assert_eq!(out.stderr.is_empty(), code == 0);
        if code != 0 {
            assert!(out.stdout.is_empty());
        }
        String::from_utf8(out.stdout).unwrap()
    }

    fn check(&self, file: &str, bytes: &[u8], header: &str, list: &str) {
        let path = self.0.join(file);
        fs::write(&path, bytes).unwrap();
        assert_eq!(self.run(&["-H", file], 0), header);
        assert_eq!(self.run(&["-l", file], 0), list);
        assert_eq!(
            self.run(&["--list", "--header", file], 0),
            format!("{header}{list}")
        );
        assert_eq!(fs::read(path).unwrap(), bytes);
        assert_eq!(fs::read_dir(&self.0).unwrap().count(), 1);
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for entry in fs::read_dir(&self.0).unwrap() {
            fs::remove_file(entry.unwrap().path()).unwrap();
        }
        fs::remove_dir(&self.0).unwrap();
    }
}

fn header(flags: u8, count: u8) -> Vec<u8> {
    let mut b = vec![0; 78];
    b[..3].copy_from_slice(b"M\n7");
    b[33] = flags;
    b[35] = 3;
    b[48..52].copy_from_slice(&70000u32.to_be_bytes());
    b[60..68].copy_from_slice(b"DATAa\xff\0b");
    b[77] = count;
    b
}

fn expected(flags: u8) -> String {
    format!(
        "name\tM\\x0a7\nflags\t{flags:#x}\nversion\t3\nmodification\t70000\ntype\tDATA\ncreator\ta\\xff\\x00b\n"
    )
}

#[test]
fn records_after_app_and_sort_info() {
    let mut b = header(8, 2);
    b[55] = 96;
    b[59] = 98;
    b.extend([
        0, 0, 0, 99, 0x53, 0xfe, 0, 1, 0, 0, 0, 101, 1, 0, 0, 2, 0, 0,
    ]);
    b.extend(b"app12345");
    Fixture::new("records").check(
        "wrong.prc",
        &b,
        &expected(8),
        "entries\t2\nindex\tsize\tattrs\tcat\tuid\n0\t2\t0x50\t3\t0xfe0001\n1\t3\t0x0\t1\t0x2\n",
    );
}

#[test]
fn resources_in_file_order() {
    let mut b = header(9, 2);
    b.extend(b"Z\tST\x01\x02\0\0\0\x64ABCD\0\x02\0\0\0\x65\0\0xyz");
    Fixture::new("resources").check(
        "wrong.pdb",
        &b,
        &expected(9),
        "entries\t2\nindex\tsize\ttype\tid\n0\t1\tZ\\x09ST\t258\n1\t2\tABCD\t2\n",
    );
}

#[test]
fn empty_databases_use_header_flags() {
    for (flags, columns) in [(0, "attrs\tcat\tuid"), (1, "type\tid")] {
        let mut b = header(flags, 0);
        b.extend([0, 0]);
        Fixture::new("empty").check(
            "db",
            &b,
            &expected(flags),
            &format!("entries\t0\nindex\tsize\t{columns}\n"),
        );
    }
}

#[test]
fn invalid_input_never_prints_a_partial_view() {
    let dir = Fixture::new("errors");
    let path = dir.0.join("db");
    let args = ["-H", "-l", "db"];
    dir.run(&args, 1);
    let mut b = header(0, 2);
    fs::write(&path, &b).unwrap();
    dir.run(&args, 1);
    b.extend([0, 0, 0, 96, 0, 0, 0, 1, 0, 0, 0, 120, 0, 0, 0, 2, 0, 0, 42]);
    fs::write(&path, &b).unwrap();
    dir.run(&args, 1);
    fs::File::create(path)
        .unwrap()
        .set_len(MAX_FILE_SIZE as u64 + 1)
        .unwrap();
    dir.run(&args, 1);
}

#[test]
fn usage_errors_precede_io() {
    let dir = Fixture::new("usage");
    for args in [
        &[][..],
        &["db"],
        &["-H"],
        &["-l", "a", "b"],
        &["-H", "db", "--port", "COM7"],
        &["--apply", "db", "-l"],
    ] {
        dir.run(args, 2);
    }
}
