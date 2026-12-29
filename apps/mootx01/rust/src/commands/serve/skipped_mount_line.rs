//! commands/serve/skipped_mount_line.rs — `skipped_mount_line`, the one report line for a skipped mount.

use super::mount_recovery_type::MountRecovery;

/// The one report line for a mount that is skipped (R-301; S-216 R2), printed on stderr
/// and written as the platform-log warning by `report_skipped_mount`. The mount is not
/// mounted and the serve carries on; a runtime open may already have written (SPEC § 10.1 D-22).
/// `typed` is the check's own message; `recovery` picks the one ending:
/// `; run \`mootx01 db unmount <name>\`.`, `; remove \`--mount <name>\` from the command.`,
/// `; run \`mootx01 db unmount <name>\` and remove \`--mount <name>\` from the command.`,
/// or no command hint. A no-command line gains a period only when one is missing,
/// preserving an already complete orphan sentence. This builder covers the CLI's
/// checks before the runtime takes over.
pub(super) fn skipped_mount_line(name: &str, typed: &str, recovery: MountRecovery) -> String {
    let line = format!("mootx01 serve: mount '{name}' skipped: {typed}");
    match recovery {
        MountRecovery::Unmount => format!("{line}; run `mootx01 db unmount {name}`."),
        MountRecovery::RemoveArgument => format!("{line}; remove `--mount {name}` from the command."),
        MountRecovery::UnmountAndRemoveArgument => {
            format!("{line}; run `mootx01 db unmount {name}` and remove `--mount {name}` from the command.")
        }
        MountRecovery::NoCommand if line.ends_with('.') => line,
        MountRecovery::NoCommand => format!("{line}."),
    }
}
