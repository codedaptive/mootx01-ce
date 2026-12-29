//! Fixtures shared by the `release` tests.

use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::time::Duration;

#[cfg(unix)]
use super::wait_for_minisign::wait_for_minisign;

/// Removes its directory on drop, on a pass and on a panic. The directory
/// comes from the production helper, so it cannot be a `ScratchDir`.
pub(super) struct RemoveOnDrop(pub(super) std::path::PathBuf);
impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Writes a shell stub whose `exec`ed sleeper retains `dir` in its argv.
/// The unique path identifies either process even if no pidfile was written.
#[cfg(unix)]
pub(super) fn write_minisign_stub(dir: &Path, body: &str) -> PathBuf {
    use std::os::unix::fs::{symlink, PermissionsExt};
    symlink("/bin/sleep", dir.join("stall-sleep")).unwrap();
    let path = dir.join("minisign");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// A signed file and its signature under `dir`. The stub alone decides the outcome.
pub(super) fn write_release_files(dir: &Path) -> (PathBuf, PathBuf) {
    let signed = dir.join("checksums.txt");
    let sig = dir.join("checksums.txt.minisig");
    std::fs::write(&signed, b"abc123  mootx01-v1.0.0-linux-x86_64.tar.gz\n").unwrap();
    std::fs::write(&sig, b"stub signature").unwrap();
    (signed, sig)
}

/// A recorded pid must be absent, including from the zombie table. The shell
/// may be killed before writing it, so also find either stub stage by its
/// unique scratch path (preserved by the sleeper symlink).
#[cfg(unix)]
pub(super) fn assert_no_stub_remains(dir: &Path, pidfile: &Path) {
    match std::fs::read_to_string(pidfile) {
        Ok(raw) if !raw.trim().is_empty() => {
            let pid: libc::pid_t = raw.trim().parse().expect("stub pid must be numeric");
            assert!(pid > 0, "stub pid must identify one process");
            // SAFETY: signal 0 only checks existence; pid is a positive process id.
            let result = unsafe { libc::kill(pid, 0) };
            let error = std::io::Error::last_os_error();
            assert!(
                result == -1 && error.raw_os_error() == Some(libc::ESRCH),
                "stub pid {pid} must be gone and reaped, got kill={result}, {error}"
            );
        }
        Ok(_) => {} // Killed between opening the pidfile and writing its contents.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("could not read {}: {error}", pidfile.display()),
    }

    // Capture to a file rather than a pipe: a large process table cannot
    // fill a pipe while the bounded helper waits for ps to exit.
    let snapshot = dir.join("processes.txt");
    let output = std::fs::File::create(&snapshot).unwrap();
    let child = Command::new("/bin/ps")
        .args(["-A", "-ww", "-o", "pid=", "-o", "args="])
        .stdin(Stdio::null())
        .stdout(Stdio::from(output))
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let status = wait_for_minisign(child, Duration::from_secs(30), "test process listing")
        .expect("process listing must finish");
    assert!(status.success(), "ps failed: {status}");
    // Lossy decode: the system-wide listing can carry non-UTF-8 argv from
    // unrelated processes, and the marker scan only needs the scratch path.
    let bytes = std::fs::read(&snapshot).unwrap();
    let processes = String::from_utf8_lossy(&bytes);
    let marker = dir.to_str().expect("scratch path must be UTF-8");
    let leftovers: Vec<_> = processes
        .lines()
        .filter(|line| line.contains(marker))
        .collect();
    assert!(leftovers.is_empty(), "stub processes remain: {leftovers:?}");
}
