use std::process::Child;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use super::{Polled, ReapPolicy};

/// Whether the child whose stdin closed exits before `until`, the end of the
/// graceful period (counted from the stop request), polling its exit. A poll
/// that fails with an error other than ECHILD is not an exit: polling goes on
/// until `until`. ECHILD is: another process reaped the child.
pub(super) fn exited_before(process: &Mutex<Child>, policy: &ReapPolicy, until: Instant) -> bool {
    loop {
        let polled = policy.try_wait(&mut process.lock().unwrap_or_else(|poisoned| poisoned.into_inner()), false);
        match polled {
            Polled::Exited => return true,
            _ if Instant::now() < until => std::thread::sleep(Duration::from_millis(10)),
            // Past `until` still running, or the OS cannot report it.
            _ => return false,
        }
    }
}
