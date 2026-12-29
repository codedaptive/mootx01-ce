use super::*;

/// Quiesce the resident daemon around `work` when `estate_pid_file` records
/// a live, identity-verified mootx01 process other than this one. That is
/// the one fact that says a resident serves THIS estate: no marker, a dead
/// one, or a recycled PID holding a different executable means the daemon is
/// left running.
///
/// Returns `work`'s result, or `None` when the daemon was running and would
/// not stop: `work` did not run, so nothing is half-done, and the caller fails
/// (an upgrade step returns the quiesce refusal; `reindex` exits non-zero).
pub(crate) fn with_resident_daemon_quiesced<T>(
    estate_pid_file: &std::path::Path,
    step: &str,
    daemon: &dyn DaemonControl,
    work: impl FnOnce() -> T,
) -> Option<T> {
    let finding = ResidentFinding::read(estate_pid_file);
    with_resident_serving(finding.serves_estate(), Some(&finding), step, daemon, work)
}
