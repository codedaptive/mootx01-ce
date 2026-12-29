use super::*;

/// Quiesce the resident daemon ONCE around a whole sequence of steps. Every
/// step still calls `with_resident_daemon_quiesced`; inside the hold it finds
/// the daemon already stopped and just does its work. One stop and one start
/// per upgrade: each restart of the resident on an encrypted estate is a
/// Keychain read, and the per-step quiesce cost the operator one prompt per
/// migration step.
pub(crate) fn hold_resident_daemon_quiesced<T>(
    estate_pid_file: &std::path::Path,
    daemon: &dyn DaemonControl,
    sequence: impl FnOnce() -> T,
) -> Option<T> {
    let finding = ResidentFinding::read(estate_pid_file);
    hold_resident_serving(finding.serves_estate(), Some(&finding), daemon, sequence)
}
