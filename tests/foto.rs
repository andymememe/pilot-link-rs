use pilot_link::palm_file::MAX_FILE_SIZE;
use std::{fs, process::Command};

fn pdb(chunks: &[&[u8]]) -> Vec<u8> {
    let mut bytes = vec![0; 80 + chunks.len() * 8];
    bytes[..11].copy_from_slice(b"sub/bad.jpg");
    bytes[33] = 0x80;
    bytes[60..68].copy_from_slice(b"FotoFoto");
    bytes[76..78].copy_from_slice(&(chunks.len() as u16).to_be_bytes());
    for (i, chunk) in chunks.iter().enumerate() {
        let pos = 78 + i * 8;
        let offset = bytes.len() as u32;
        bytes[pos..pos + 4].copy_from_slice(&offset.to_be_bytes());
        bytes[pos + 7] = i as u8 + 1;
        bytes.extend_from_slice(b"DBLK\0\0");
        bytes.extend_from_slice(&(chunk.len() as u16).to_be_bytes());
        bytes.extend_from_slice(chunk);
    }
    bytes
}

#[test]
fn offline_foto() {
    let dir = std::env::temp_dir().join(format!("pilot-foto-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("sub")).unwrap();
    let input = dir.join("in file");
    let output = dir.join("out file");
    let run = |args: &[&str], code| {
        let result = Command::new(env!("CARGO_BIN_EXE_pilot-link"))
            .current_dir(&dir)
            .arg("foto")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(code), "{args:?}: {result:?}");
        assert_eq!(result.stderr.is_empty(), code == 0);
        assert!(result.stdout.is_empty());
        assert!(!dir.join("sub/bad.jpg").exists());
    };
    let args = ["-c", "in file", "--output", "out file"];
    run(&args[..3], 2);
    run(&["--convert", "in file", "--port", "out file"], 2);
    let mut full = vec![0xff, 0xd8];
    full.resize(4094, 1);
    full.extend_from_slice(&[0xff, 0xd9]);
    fs::write(&input, pdb(&[&full, &[]])).unwrap();
    run(&["--convert", "in file", "--output", "out file"], 0);
    assert_eq!(fs::read(&output).unwrap(), full);
    let first = b"\xff\xd8abc";
    let last = b"de\xff\xd9";
    let valid = pdb(&[first, last]);
    fs::write(&input, &valid).unwrap();
    run(&args, 1);
    run(&["-c", "in file", "--output", "in file"], 1);
    assert_eq!(fs::read(&input).unwrap(), valid);
    assert_eq!(fs::read(&output).unwrap(), full);
    fs::remove_file(&output).unwrap();
    run(&args, 0);
    assert_eq!(fs::read(&output).unwrap(), b"\xff\xd8abcde\xff\xd9");
    fs::remove_file(&output).unwrap();

    let reject = |bytes: Vec<u8>| {
        fs::write(&input, &bytes).unwrap();
        run(&args, 1);
        assert_eq!(fs::read(&input).unwrap(), bytes);
        assert!(!output.exists());
    };
    for index in [33, 60, 64, 96, 100, 103] {
        let mut bad = valid.clone();
        bad[index] ^= 1;
        reject(bad);
    }
    reject(valid[..valid.len() - 1].to_vec());
    reject(pdb(&[last, first]));
    reject(pdb(&[first]));
    reject(pdb(&[first, &[], last]));
    reject(pdb(&[&full, &[], last]));
    reject(pdb(&[&[]]));
    reject(pdb(&[first, &[0; 4097], last]));
    reject(pdb(&[&full])[..95].to_vec());
    fs::File::create(&input)
        .unwrap()
        .set_len(MAX_FILE_SIZE as u64 + 1)
        .unwrap();
    run(&args, 1);
    assert!(!output.exists());
    fs::remove_file(input).unwrap();
    fs::remove_dir(dir.join("sub")).unwrap();
    fs::remove_dir(dir).unwrap();
}
