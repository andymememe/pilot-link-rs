use super::*;
use serde_derive::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Config {
    root: PathBuf,
    source: String,
    init: bool,
    overwrite: bool,
    delete: bool,
}
impl Config {
    pub(super) fn parse(
        &mut self,
        key: &str,
        args: &mut impl Iterator<Item = String>,
    ) -> Result<(), &'static str> {
        let mut value = || {
            args.next()
                .filter(|s| !s.is_empty() && !s.starts_with('-'))
                .ok_or("missing sync argument")
        };
        match key {
            "--root" if self.root.as_os_str().is_empty() => self.root = value()?.into(),
            "--source" if self.source.is_empty() => self.source = value()?,
            "--init" if !self.init => self.init = true,
            "--allow-delete" if !self.delete => self.delete = true,
            "--allow-overwrite" if !self.overwrite => self.overwrite = true,
            _ => return Err("unexpected or repeated sync option"),
        }
        Ok(())
    }
    pub(super) fn validate(&self, apply: bool) -> Result<(), &'static str> {
        if self.root.file_name().is_none()
            || self.source.is_empty()
            || !self
                .source
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return Err("sync requires --root and --source (ASCII identifier)");
        }
        if (self.delete || self.overwrite) && (!apply || self.init) {
            return Err("permissions require --apply on an existing sync");
        }
        Ok(())
    }
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn ensure(ok: bool, msg: &str) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::other(msg.to_owned()))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Stamp {
    name: Vec<u8>,
    kind: [u8; 4],
    creator: [u8; 4],
    resource: bool,
    full: String,
    comparison: String,
}
impl Stamp {
    fn new(db: &Database, data: &[u8]) -> Self {
        let info = &db.header.info;
        let resource = db.header.flags & 1 != 0;
        let full = hash(data);
        let comparison = if resource
            && info.name == b"Saved Preferences"
            && info.database_type == *b"sprf"
            && info.creator == *b"psys"
        {
            let mut copy = data.to_vec();
            copy[40..44].fill(0);
            copy[48..52].fill(0);
            hash(&copy)
        } else {
            full.clone()
        };
        Self {
            name: info.name.clone(),
            kind: info.database_type,
            creator: info.creator,
            resource,
            full,
            comparison,
        }
    }
    fn file(&self) -> io::Result<String> {
        filename(&self.name, self.resource)
    }
    fn identity(&self) -> ([u8; 4], [u8; 4], bool) {
        (self.kind, self.creator, self.resource)
    }
}
type Index = BTreeMap<String, Stamp>;
#[derive(Default, PartialEq, Eq)]
struct Snapshot {
    index: Index,
    files: BTreeMap<String, Vec<u8>>,
}
impl Snapshot {
    fn check(&self, stamp: &Stamp) -> io::Result<()> {
        ensure(
            self.index.get(&stamp.file()?) == Some(stamp),
            "Palm contents changed",
        )
    }
    fn add(&mut self, stamp: Stamp, data: Vec<u8>) -> io::Result<()> {
        let key = stamp.file()?;
        ensure(
            self.index.insert(key.clone(), stamp).is_none(),
            "duplicate database",
        )?;
        self.files.insert(key, data);
        Ok(())
    }
}
#[derive(Default, Serialize, Deserialize, PartialEq, Eq)]
struct Manifest {
    format: String,
    source: String,
    rom: u32,
    dlp: Option<(u16, u16)>,
    skipped: Vec<Vec<u8>>,
    base: Index,
    published: Index,
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Equal,
    Local,
    Add,
    Overwrite,
    Delete,
    Conflict,
}
fn decide(base: Option<&Stamp>, host: Option<&Stamp>, palm: Option<&Stamp>) -> Action {
    let [b, h, p] = [base, host, palm].map(|s| s.map(|x| &x.comparison));
    if h == p {
        Action::Equal
    } else if p == b {
        Action::Local
    } else if h != b {
        Action::Conflict
    } else if p.is_none() {
        Action::Delete
    } else if h.is_none() {
        Action::Add
    } else {
        Action::Overwrite
    }
}

fn merge(
    cfg: &Config,
    base: &Index,
    host: &Snapshot,
    palm: &Snapshot,
    skipped: &[Vec<u8>],
) -> io::Result<(Index, Snapshot)> {
    let keys: BTreeSet<_> = base
        .keys()
        .chain(host.index.keys())
        .chain(palm.index.keys())
        .collect();
    let mut names = HashSet::new();
    let mut next = Snapshot::default();
    let mut common = Index::new();
    let mut blocked = 0;
    let mut changed = 0;
    for k in keys {
        let (b, h, p) = (base.get(k), host.index.get(k), palm.index.get(k));
        let stamp = b.or(h).or(p).unwrap();
        ensure(
            names.insert(k[..k.len() - 4].to_ascii_lowercase()) && !skipped.contains(&stamp.name),
            "name collision or excluded database",
        )?;
        ensure(
            [b, h, p]
                .into_iter()
                .flatten()
                .all(|s| s.identity() == stamp.identity()),
            "database type or creator changed",
        )?;
        for side in [&host.index, &palm.index] {
            if b.is_some() && !side.contains_key(k) {
                ensure(
                    !side.iter().any(|(key, s)| {
                        !base.contains_key(key) && s.identity() == stamp.identity()
                    }),
                    "possible rename",
                )?;
            }
        }
        let action = decide(b, h, p);
        let reason = match action {
            Action::Conflict => "conflict",
            Action::Overwrite if !cfg.overwrite => "requires --allow-overwrite",
            Action::Delete if !cfg.delete => "requires --allow-delete",
            _ => "",
        };
        println!("{k}: {action:?} {reason}");
        if !reason.is_empty() {
            blocked += 1;
            continue;
        }
        let (selected, baseline) = match action {
            Action::Local => (host, b),
            Action::Equal => (
                host,
                if b.is_some() && b.map(|s| &s.comparison) == h.map(|s| &s.comparison) {
                    b
                } else {
                    h
                },
            ),
            _ => {
                changed += 1;
                (palm, p)
            }
        };
        if let Some(s) = baseline {
            common.insert(k.clone(), s.clone());
        }
        if let Some(s) = selected.index.get(k) {
            next.add(s.clone(), selected.files[k].clone())?;
        }
    }
    println!("{changed} changes, {blocked} blocked");
    ensure(blocked == 0, "sync blocked, no version published")?;
    Ok((common, next))
}

fn read(path: &Path) -> io::Result<Vec<u8>> {
    let meta = path.symlink_metadata()?;
    reject_link(&meta)?;
    ensure(
        meta.is_file() && meta.len() <= MAX_FILE_SIZE as u64,
        "invalid sync file",
    )?;
    fs::read(path)
}
fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut f = File::create_new(path)?;
    f.write_all(data)?;
    f.sync_all()
}
fn valid_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn list(path: &Path) -> io::Result<BTreeSet<String>> {
    verify_directory(path)?;
    fs::read_dir(path)?
        .map(|e| {
            let entry = e?;
            reject_link(&entry.path().symlink_metadata()?)?;
            entry
                .file_name()
                .into_string()
                .map_err(|_| io::Error::other("invalid filename"))
        })
        .collect()
}
fn load_version(dir: &Path, digest: &str) -> io::Result<(Manifest, Snapshot)> {
    ensure(
        list(dir)? == BTreeSet::from(["manifest.json".into(), "files".into()]),
        "unexpected version contents",
    )?;
    let bytes = read(&dir.join("manifest.json"))?;
    ensure(hash(&bytes) == digest, "manifest checksum mismatch")?;
    let manifest: Manifest = serde_json::from_slice(&bytes)?;
    let mut host = Snapshot::default();
    let files = dir.join("files");
    for k in list(&files)? {
        let data = read(&files.join(&k))?;
        let db = read_database(&data)?;
        let stamp = Stamp::new(&db, &data);
        ensure(stamp.file()? == k, "unexpected file or header mismatch")?;
        host.add(stamp, data)?;
    }
    Ok((manifest, host))
}
#[derive(Default, PartialEq, Eq)]
struct State {
    version: u64,
    manifest: Manifest,
    host: Snapshot,
}
fn load(root: &Path, locked: bool) -> io::Result<State> {
    load_current(root, locked, None)
}

fn load_current(root: &Path, locked: bool, staged: Option<u64>) -> io::Result<State> {
    if !root.try_exists()? {
        return Ok(State::default());
    }
    let mut names = list(root)?;
    if locked {
        ensure(names.remove("LOCK"), "lock missing")?;
    }
    if let Some(n) = staged {
        ensure(
            names.remove(&format!("v{n}")) && names.remove("NEXT"),
            "staged version missing",
        )?;
    }
    if names.is_empty() {
        return Ok(State::default());
    }
    ensure(
        names.remove("CURRENT"),
        "missing CURRENT or interrupted sync",
    )?;
    let raw = String::from_utf8(read(&root.join("CURRENT"))?).map_err(io::Error::other)?;
    let (id, digest) = raw
        .split_once(' ')
        .ok_or(io::Error::other("invalid CURRENT"))?;
    let version = id.parse::<u64>().map_err(io::Error::other)?;
    ensure(
        valid_hash(digest)
            && version > 0
            && version == names.len() as u64
            && id == version.to_string(),
        "unexpected files or incomplete publication",
    )?;
    for n in 1..=version {
        ensure(
            names.contains(&format!("v{n}")) && root.join(format!("v{n}")).is_dir(),
            "invalid version history",
        )?;
    }
    let (manifest, host) = load_version(&root.join(format!("v{version}")), digest)?;
    Ok(State {
        version,
        manifest,
        host,
    })
}
fn publish(
    root: &Path,
    old: &State,
    manifest: &Manifest,
    next: &Snapshot,
    available: u64,
) -> io::Result<()> {
    let n = old.version + 1;
    let dir = root.join(format!("v{n}"));
    let files = dir.join("files");
    let bytes = serde_json::to_vec(manifest)?;
    let digest = hash(&bytes);
    let size = next.files.values().map(|v| v.len() as u64).sum::<u64>() + bytes.len() as u64;
    ensure(available > size, "insufficient space")?;
    ensure(load(root, true)? == *old, "host changed before publication")?;
    fs::create_dir(&dir)?;
    fs::create_dir(&files)?;
    for (name, data) in &next.files {
        write(&files.join(name), data)?;
    }
    write(&dir.join("manifest.json"), &bytes)?;
    let (check, snapshot) = load_version(&dir, &digest)?;
    ensure(check == *manifest && snapshot == *next, "readback mismatch")?;
    let tmp = root.join("NEXT");
    write(&tmp, format!("{n} {digest}").as_bytes())?;
    ensure(
        load_current(root, true, Some(n))? == *old,
        "host changed during staging",
    )?;
    fs::rename(tmp, root.join("CURRENT"))?;
    let published = load(root, true)
        .map_err(|e| io::Error::other(format!("CURRENT switched, verify before retry: {e}")))?;
    ensure(
        published.version == n && published.manifest == *manifest && published.host == *next,
        "CURRENT switched, published version differs",
    )?;
    Ok(())
}

struct Lock(PathBuf);
impl Drop for Lock {
    fn drop(&mut self) {
        if let Err(e) = fs::remove_file(&self.0) {
            eprintln!("Cannot release lock: {e}");
        }
    }
}
impl Config {
    pub(super) fn run(
        &self,
        apply: bool,
        timeout: Duration,
        connect: impl FnOnce() -> Result<SerialSession, String>,
    ) -> io::Result<()> {
        let root = std::path::absolute(&self.root)?;
        ensure(
            !root
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir)),
            "parent traversal",
        )?;
        verify_directory(&output_parent(&root)?)?;
        let _lock = if apply {
            if !root.try_exists()? {
                ensure(self.init, "use --init --apply for first sync")?;
                fs::create_dir(&root)?;
            }
            verify_directory(&root)?;
            let path = root.join("LOCK");
            File::create_new(&path)?;
            Some(Lock(path))
        } else {
            None
        };
        let old = load(&root, apply)?;
        println!("Source {} current v{}", self.source, old.version);
        if old.version == 0 {
            ensure(!apply || self.init, "initial sync requires --init")?;
        } else {
            ensure(
                !self.init
                    && old.manifest.source == self.source
                    && old.manifest.format == "m51-m4-v1",
                "source, format or initialization mismatch",
            )?;
        }
        let mut palm = Snapshot::default();
        let (system, mut skipped) =
            connect()
                .map_err(io::Error::other)?
                .sync_snapshot(timeout, |check, db| {
                    let mut data = Vec::new();
                    write_database(&mut data, db)?;
                    let stamp = Stamp::new(db, &data);
                    if check {
                        return palm.check(&stamp);
                    }
                    palm.add(stamp, data)
                })?;
        ensure(!palm.index.is_empty(), "empty Palm inventory")?;
        skipped.sort();
        for name in &skipped {
            println!("Skipped {}", display_bytes(name));
        }
        let mut manifest = Manifest {
            source: self.source.clone(),
            format: "m51-m4-v1".into(),
            rom: system.rom_version,
            dlp: system.dlp_version,
            skipped,
            ..Manifest::default()
        };
        if old.version != 0 {
            ensure(
                old.manifest.rom == manifest.rom
                    && old.manifest.dlp == manifest.dlp
                    && old.manifest.skipped == manifest.skipped,
                "device or exclusions changed",
            )?;
        }
        let (base, next) = merge(
            self,
            &old.manifest.base,
            &old.host,
            &palm,
            &manifest.skipped,
        )?;
        manifest.base = base;
        manifest.published = next.index.clone();
        if !apply {
            println!("Preview only");
            return Ok(());
        }
        if old.manifest.base == manifest.base && old.host == next {
            println!("No changes");
            return Ok(());
        }
        publish(&root, &old, &manifest, &next, fs2::available_space(&root)?)?;
        println!("Published v{}", old.version + 1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(name: &[u8], v: u8) -> (Stamp, Vec<u8>) {
        let mut data = vec![0; 80];
        data[..name.len()].copy_from_slice(name);
        data[33] = 1;
        data[35] = v;
        data[60..68].copy_from_slice(b"sprfpsys");
        (Stamp::new(&read_database(&data).unwrap(), &data), data)
    }
    fn snapshot(v: u8) -> Snapshot {
        let (s, data) = sample(b"Test", v);
        let mut snap = Snapshot::default();
        snap.add(s, data).unwrap();
        snap
    }
    #[test]
    fn preferences_exception_is_narrow() {
        for name in [b"Saved Preferences".as_slice(), b"Other"] {
            let (a, mut bytes) = sample(name, 1);
            bytes[43] = 1;
            bytes[51] = 2;
            let b = Stamp::new(&read_database(&bytes).unwrap(), &bytes);
            assert_ne!(a.full, b.full);
            assert_eq!(a.comparison == b.comparison, name == b"Saved Preferences");
            bytes[35] = 3;
            assert_ne!(
                a.comparison,
                Stamp::new(&read_database(&bytes).unwrap(), &bytes).comparison
            );
        }
    }
    #[test]
    fn three_way_cases() {
        use Action::*;
        let a = sample(b"Test", 1).0;
        let b = sample(b"Test", 2).0;
        let c = sample(b"Test", 3).0;
        let (a, b, c, n) = (Some(&a), Some(&b), Some(&c), None);
        for (base, host, palm, want) in [
            (a, a, a, Equal),
            (n, b, b, Equal),
            (a, n, n, Equal),
            (a, b, b, Equal),
            (n, n, a, Add),
            (a, a, b, Overwrite),
            (a, a, n, Delete),
            (a, n, a, Local),
            (a, b, a, Local),
            (n, a, n, Local),
            (n, a, b, Conflict),
            (a, b, c, Conflict),
            (a, n, b, Conflict),
            (a, b, n, Conflict),
        ] {
            assert_eq!(decide(base, host, palm), want);
        }
    }
    #[test]
    fn rights_never_resolve_conflicts_or_exclusions() {
        let a = snapshot(1);
        let b = snapshot(2);
        let c = snapshot(3);
        let empty = Snapshot::default();
        for delete in [false, true] {
            for overwrite in [false, true] {
                let cfg = Config {
                    delete,
                    overwrite,
                    ..Config::default()
                };
                let plan = |h, p| merge(&cfg, &a.index, h, p, &[]);
                assert_eq!(plan(&a, &empty).is_ok(), delete);
                assert_eq!(plan(&a, &b).is_ok(), overwrite);
                assert!(plan(&b, &c).is_err());
                assert!(merge(&cfg, &a.index, &a, &empty, &[b"Test".to_vec()]).is_err());
                let (base, next) = plan(&b, &a).unwrap();
                assert_eq!(base, a.index);
                assert!(next == b);
            }
        }
    }
    #[test]
    fn publication_checks_drift_and_rejects_partial_state() -> io::Result<()> {
        let parent = std::env::temp_dir().canonicalize()?;
        let root = parent.join(format!(
            "m51-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root)?;
        let lock = root.join("LOCK");
        File::create_new(&lock)?;
        assert!(File::create_new(&lock).is_err());
        assert!(load(&root, false).is_err());
        let a = snapshot(1);
        let m = Manifest {
            base: a.index.clone(),
            published: a.index.clone(),
            ..Manifest::default()
        };
        let err = publish(&root, &State::default(), &m, &a, 0).unwrap_err();
        assert_eq!(err.to_string(), "insufficient space");
        assert!(!root.join("v1").exists());
        publish(&root, &State::default(), &m, &a, u64::MAX)?;
        let old = load(&root, true)?;
        assert!(old.host == a);
        let file = root.join("v1/files/Test.prc");
        fs::write(&file, &snapshot(2).files["Test.prc"])?;
        assert!(publish(&root, &old, &m, &a, u64::MAX).is_err());
        assert!(!root.join("v2").exists());
        fs::write(file, &a.files["Test.prc"])?;
        let pointer = read(&root.join("CURRENT"))?;
        fs::create_dir(root.join("v2"))?;
        assert!(load(&root, true).is_err());
        assert_eq!(read(&root.join("CURRENT"))?, pointer);
        fs::remove_dir(root.join("v2"))?;
        fs::write(root.join("v1/manifest.json"), b"{}")?;
        assert!(load(&root, true).is_err());
        assert_eq!(root.canonicalize()?.parent(), Some(parent.as_path()));
        fs::remove_dir_all(root)
    }
    #[test]
    fn rejects_source_drift_case_collisions_and_renames() {
        let a = snapshot(1);
        assert!(a.check(&sample(b"Test", 2).0).is_err());
        assert!(a.check(&sample(b"Test", 1).0).is_ok());
        let mut b = Snapshot::default();
        let (s, data) = sample(b"test", 1);
        b.add(s, data).unwrap();
        let cfg = Config {
            delete: true,
            overwrite: true,
            ..Config::default()
        };
        assert!(merge(&cfg, &Index::new(), &a, &b, &[]).is_err());
        assert!(merge(&cfg, &a.index, &a, &b, &[]).is_err());
    }
    #[test]
    fn options_are_scoped() {
        for args in [
            "--root d --source id --allow-delete",
            "--root d --source id --apply --init --allow-overwrite",
            "--root d --source id --apply --apply",
            "--root d",
            "--source id",
        ] {
            assert!(
                options(
                    "sync",
                    format!("--port test {args}")
                        .split_whitespace()
                        .map(str::to_owned)
                )
                .is_err()
            );
        }
    }
}
