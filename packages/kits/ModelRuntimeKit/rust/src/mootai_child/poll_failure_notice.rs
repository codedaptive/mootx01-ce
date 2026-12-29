/// The standard-error line for a child whose exit could not be polled:
/// `signalled` says whether a SIGKILL had already been sent to it (by a retained
/// fallback stop) before the poll failed.
pub(super) fn poll_failure_notice(process_id: u32, error: &std::io::Error, signalled: bool) -> String {
    let sent = if signalled { "it was signalled earlier and not reaped" } else { "it was not signalled and not reaped" };
    format!("mootai child {process_id}: its exit could not be polled ({error}); {sent}")
}
