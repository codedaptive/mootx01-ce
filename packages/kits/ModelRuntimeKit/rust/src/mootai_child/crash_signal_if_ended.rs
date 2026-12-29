use std::process::Child;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use super::crash_signal;

/// The crash signal `process` ended with, if it ended by itself within
/// `within` (sampled before the parent's own kill, which would make every
/// child look signalled) and the signal is a crash (`CRASH_SIGNALS`).
pub(super) fn crash_signal_if_ended(process: &Mutex<Child>, within: Duration) -> Option<i32> {
    let deadline = Instant::now() + within;
    loop {
        let exited = process.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).try_wait();
        match exited {
            Ok(Some(status)) => return crash_signal(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => return None,
        }
    }
}
