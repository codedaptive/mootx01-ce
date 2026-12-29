//! The setup the integration program's tests share: a scratch directory, the aria-mcp binary runner, optional file bytes.

use crate::aria_mcp_command::aria_mcp_command;
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static SCRATCH_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(crate) struct Scratch(pub(crate) PathBuf);

impl Scratch {
    pub(crate) fn new() -> Self {
        loop {
            let sequence = SCRATCH_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "aria-mcp-integration-{}-{sequence}", std::process::id()
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create scratch directory: {error}"),
            }
        }
    }

    pub(crate) fn configuration(&self) -> PathBuf {
        self.0.join("mootx01")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(crate) enum Mootx01Env {
    Cleared,
    Inherited,
}

pub(crate) const LIVE: &[(&str, Option<&str>)] = &[("MOOTX01_HTTP_PORT", None), ("MOOTX01_FROZEN", None)];
pub(crate) const FROZEN: &[(&str, Option<&str>)] = &[("MOOTX01_HTTP_PORT", None), ("MOOTX01_FROZEN", Some("1"))];

pub(crate) fn run_aria_mcp(
    scratch: &Scratch,
    arguments: &[&str],
    inherited: Mootx01Env,
    overrides: &[(&str, Option<&str>)],
) -> Output {
    crate::settle_first_start::settle_first_start();
    let mut child = aria_mcp_command(scratch, arguments, inherited, overrides)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn aria-mcp");
    let stdout_reader = drain(child.stdout.take().expect("piped stdout"));
    let stderr_reader = drain(child.stderr.take().expect("piped stderr"));
    let deadline = Instant::now() + Duration::from_secs(10);
    let timed_out = loop {
        if child.try_wait().expect("poll aria-mcp").is_some() { break false; }
        if Instant::now() >= deadline {
            let _ = child.kill();
            break true;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let status = child.wait().expect("reap aria-mcp");
    let stdout = stdout_reader.join().expect("stdout reader");
    let stderr = stderr_reader.join().expect("stderr reader");
    assert!(!timed_out, "aria-mcp exceeded ten seconds: {}", String::from_utf8_lossy(&stderr));
    Output { status, stdout, stderr }
}

fn drain(mut pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes).expect("read aria-mcp pipe");
        bytes
    })
}

pub(crate) fn optional_bytes(path: &Path) -> Option<Vec<u8>> {
    match std::fs::read(path) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

pub(crate) fn tree(root: &Path) -> Vec<PathBuf> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries {
            let path = entry.expect("read scratch entry").path();
            out.push(path.strip_prefix(root).expect("entry under root").to_path_buf());
            if std::fs::symlink_metadata(&path).map(|m| m.is_dir()).unwrap_or(false) {
                walk(root, &path, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

pub(crate) fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    tree(root)
        .into_iter()
        .filter(|path| !path.file_name().expect("path has a name").to_string_lossy().ends_with("-shm"))
        .map(|path| {
            let full_path = root.join(&path);
            let metadata = std::fs::symlink_metadata(&full_path).expect("stat scratch entry");
            let bytes = metadata.is_file().then(|| std::fs::read(full_path).expect("read scratch file"));
            (path, bytes)
        })
        .collect()
}
