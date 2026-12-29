//! core/gate_liveness_exit/effects_production.rs — the real steps of the gate
//! liveness exit.

use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use super::Effects;

/// The exit's work, held so a failed thread spawn can still run it.
type Work = Box<dyn FnOnce() + Send>;

impl Effects {
    /// The real steps. The exit runs on a new thread because AriaMcpKit calls
    /// the reporter on the accept thread, which must not block. The report
    /// goes to stdout, which launchd redirects to the job's out log on macOS; a
    /// resident serve's stdout carries no JSON-RPC, so the line cannot corrupt
    /// a transport. Rust binaries start with SIGPIPE ignored, so a write to a
    /// closed stdout or stderr returns EPIPE instead of killing the process
    /// before the marker removal and the exit. The fatal line goes to stderr
    /// and the platform log; a report that cannot be written, or a marker that
    /// cannot be removed (other than one already gone), is logged the same way
    /// and the exit goes on. The report is flushed before `exit` runs.
    pub fn production() -> Effects {
        Effects::live(
            detach,
            |line: &str| {
                // A failed stderr write is dropped: there is nowhere left to
                // report it, and the platform log below still gets the line.
                let _ = io::stderr().write_all(format!("{line}\n").as_bytes());
                crate::core::platform_log::report_fatal(line);
            },
            |data: &[u8]| {
                let mut stdout = io::stdout().lock();
                stdout.write_all(data)?;
                stdout.flush()
            },
            |path: &Path| std::fs::remove_file(path),
            |code| std::process::exit(code),
        )
    }
}

/// Runs `work` on a new thread; if the thread cannot be spawned, runs it on
/// the calling thread, because the exit must still happen.
fn detach(work: Work) {
    let slot = Arc::new(Mutex::new(Some(work)));
    let thread_slot = Arc::clone(&slot);
    let spawned = std::thread::Builder::new().name("gate-liveness-exit".into()).spawn(move || {
        if let Some(work) = take(&thread_slot) {
            work();
        }
    });
    if spawned.is_err() {
        if let Some(work) = take(&slot) {
            work();
        }
    }
}

/// The work in `slot`, once: whichever thread takes it first runs it.
fn take(slot: &Mutex<Option<Work>>) -> Option<Work> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).take()
}
