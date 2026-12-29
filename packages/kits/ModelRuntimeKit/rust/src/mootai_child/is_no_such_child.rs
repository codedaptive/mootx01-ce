/// Whether a poll error is ECHILD: the OS has no child of this process with
/// that pid. Rust's `Child` caches only the status its own wait read, so a
/// reap by another process (a `waitpid(-1)` elsewhere, or SIGCHLD ignored) shows
/// as ECHILD on the next poll.
pub(super) fn is_no_such_child(error: &std::io::Error) -> bool {
    #[cfg(unix)]
    { error.raw_os_error() == Some(libc::ECHILD) }
    #[cfg(not(unix))]
    { let _ = error; false }
}
