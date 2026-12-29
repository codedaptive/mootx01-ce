// codechi:test rit
// watch_drain_errors.rs — fail-closed drain of `FilesystemBackend` watches
// (QUEUEKIT_SPEC §5 B-3).
//
// A claim error during a drain pass, and an error returned by the handler, end
// the watch with that error. Neither is collapsed into an empty pass that keeps
// the watch running. Both watch paths are covered in every build: `watch`
// (evented when the `watch` feature is on, the poll loop otherwise) and
// `poll_watch_loop` called directly.
//
// Fault seam: `claim/` is set to mode 0o000, so the `new/` → `claim/` rename in
// the claim step fails with EACCES and surfaces as `QueueError::RenameFailed`.
// A drop guard restores the mode, so the directory can be removed even when an
// assertion fails. Root bypasses directory permission checks, so the rename
// succeeds as root; the tests that use this seam skip themselves when a probe
// write into a 0o000 directory succeeds.
//
// Determinism: no test orders events with a sleep. Each watch runs on its own
// thread and sends its result on a channel; the test waits with `recv_timeout`
// bounded by `UPPER_BOUND`. The bound only turns a watch that keeps running into
// a failure; no assertion depends on how quickly the error arrives. A watch that
// never ends leaves its thread blocked, which the test process outlives.

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
#[cfg(unix)]
use std::path::Path;
#[cfg(unix)]
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

use queuekit::backend::WatchHandler;
use queuekit::{FilesystemBackend, QueueBackend, QueueError};

use crate::filesystem_support::{make_dir, watch_job};

/// Upper bound for every wait in this file. A correct watch ends far sooner.
const UPPER_BOUND: Duration = Duration::from_secs(10);

/// Which watch entry point a test drives.
#[derive(Clone, Copy, Debug)]
enum WatchPath {
    /// `QueueBackend::watch`: the evented path in a default build.
    Watch,
    /// `FilesystemBackend::poll_watch_loop`: the 200 ms poll path.
    Poll,
}

#[cfg(unix)]
fn lock(dir: &Path) {
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o000)).unwrap();
}

/// Whether a 0o000 directory refuses writes for this process. It does not for
/// root (which ignores directory modes), and then the seam injects no fault.
/// Probed with a write rather than an euid check: `libc` is not a dependency.
#[cfg(unix)]
fn permission_seam_works() -> bool {
    let dir = make_dir("probe");
    lock(&dir);
    let refused = std::fs::File::create(dir.join("probe")).is_err();
    let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755));
    let _ = std::fs::remove_dir_all(&dir);
    refused
}

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        #[cfg(unix)]
        let _ = std::fs::set_permissions(self.0.join("claim"), std::fs::Permissions::from_mode(0o755));
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs the chosen watch on its own thread; the receiver yields its result.
fn start(backend: Arc<FilesystemBackend>, path: WatchPath, handler: WatchHandler) -> mpsc::Receiver<Result<(), QueueError>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = match path {
            WatchPath::Watch => backend.watch(handler),
            WatchPath::Poll => backend.poll_watch_loop(handler),
        };
        let _ = tx.send(result);
    });
    rx
}

fn ended(rx: &mpsc::Receiver<Result<(), QueueError>>, what: &str) -> Result<(), QueueError> {
    rx.recv_timeout(UPPER_BOUND).unwrap_or_else(|_| panic!("watch kept running after {what}"))
}

// (a) The initial drain's claim fails: the watch returns `RenameFailed` and never
// calls the handler.
#[cfg(unix)]
fn initial_drain_failure_ends_the_watch(path: WatchPath) {
    if !permission_seam_works() {
        eprintln!("skipped: the 0o000 claim/ seam does not fail as root");
        return;
    }
    let dir = make_dir("initial");
    let _cleanup = Cleanup(dir.clone());
    let backend = Arc::new(FilesystemBackend::new(&dir, 1).unwrap());
    backend.write(&watch_job("a", "watch-err")).unwrap();
    lock(&dir.join("claim"));

    let calls = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&calls);
    let rx = start(Arc::clone(&backend), path, Box::new(move |_, _| {
        c.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }));

    let result = ended(&rx, "its initial drain failed");
    assert!(matches!(result, Err(QueueError::RenameFailed { .. })), "{path:?}: {result:?}");
    assert_eq!(calls.load(Ordering::SeqCst), 0, "{path:?}");
}

// (b) A claim fails after the watch is running: the handler for job A locks
// `claim/` and writes job B, so claiming B fails and the watch returns
// `RenameFailed`. B never reaches the handler.
#[cfg(unix)]
fn later_drain_failure_ends_the_watch(path: WatchPath) {
    if !permission_seam_works() {
        eprintln!("skipped: the 0o000 claim/ seam does not fail as root");
        return;
    }
    let dir = make_dir("later");
    let _cleanup = Cleanup(dir.clone());
    let backend = Arc::new(FilesystemBackend::new(&dir, 1).unwrap());
    backend.write(&watch_job("a", "watch-err")).unwrap();

    let calls = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&calls);
    let writer = Arc::clone(&backend);
    let claim = dir.join("claim");
    let rx = start(Arc::clone(&backend), path, Box::new(move |_, _| {
        if c.fetch_add(1, Ordering::SeqCst) == 0 {
            lock(&claim);
            writer.write(&watch_job("b", "watch-err"))?;
        }
        Ok(())
    }));

    let result = ended(&rx, "a later claim failed");
    assert!(matches!(result, Err(QueueError::RenameFailed { .. })), "{path:?}: {result:?}");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "{path:?}: job B must not reach the handler");
}

// (c) The handler returns an error: the watch returns that same error.
fn handler_error_ends_the_watch(path: WatchPath) {
    let dir = make_dir("handler");
    let _cleanup = Cleanup(dir.clone());
    let backend = Arc::new(FilesystemBackend::new(&dir, 1).unwrap());
    backend.write(&watch_job("a", "watch-err")).unwrap();

    let rx = start(Arc::clone(&backend), path, Box::new(|_, _| {
        Err(QueueError::WatcherFailed("handler-boom".to_string()))
    }));

    let result = ended(&rx, "its handler failed");
    match result {
        Err(QueueError::WatcherFailed(msg)) => assert_eq!(msg, "handler-boom", "{path:?}"),
        other => panic!("{path:?}: expected the handler's error, got {other:?}"),
    }
}

#[test]
#[cfg(unix)]
fn watch_returns_the_initial_drain_error() {
    initial_drain_failure_ends_the_watch(WatchPath::Watch);
}

#[test]
#[cfg(unix)]
fn poll_watch_loop_returns_the_initial_drain_error() {
    initial_drain_failure_ends_the_watch(WatchPath::Poll);
}

#[test]
#[cfg(unix)]
fn watch_returns_a_later_drain_error() {
    later_drain_failure_ends_the_watch(WatchPath::Watch);
}

#[test]
#[cfg(unix)]
fn poll_watch_loop_returns_a_later_drain_error() {
    later_drain_failure_ends_the_watch(WatchPath::Poll);
}

#[test]
fn watch_returns_the_handler_error() {
    handler_error_ends_the_watch(WatchPath::Watch);
}

#[test]
fn poll_watch_loop_returns_the_handler_error() {
    handler_error_ends_the_watch(WatchPath::Poll);
}
