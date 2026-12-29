//! commands/serve/mount_recovery.rs — `mount_recovery`, which picks a skipped mount's `MountRecovery` from where the
//! mount came from.

use super::mount_recovery_type::MountRecovery;

/// The recovery for a skipped mount that is not an orphan, from where `name` came
/// from: `recorded` is the recorded mounts this serve applies
/// (`applied_recorded_names`), `argv` the serve's `--mount` names.
/// Recorded and given: `UnmountAndRemoveArgument`; recorded only: `Unmount`;
/// otherwise `RemoveArgument`.
pub(super) fn mount_recovery(name: &str, recorded: &[String], argv: &[String]) -> MountRecovery {
    let is_recorded = recorded.iter().any(|kept| kept == name);
    let is_given = argv.iter().any(|given| given == name);
    match (is_recorded, is_given) {
        (true, true) => MountRecovery::UnmountAndRemoveArgument,
        (true, false) => MountRecovery::Unmount,
        (false, _) => MountRecovery::RemoveArgument,
    }
}
