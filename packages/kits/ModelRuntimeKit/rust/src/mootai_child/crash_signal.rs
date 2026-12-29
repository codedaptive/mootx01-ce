#[cfg(unix)]
use super::MootAIChild;

#[cfg(unix)]
pub(super) fn crash_signal(status: std::process::ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    status.signal().filter(|signal| MootAIChild::CRASH_SIGNALS.contains(signal))
}

/// No signals end a process here, so no ending is read as a crash.
#[cfg(not(unix))]
pub(super) fn crash_signal(_: std::process::ExitStatus) -> Option<i32> { None }
