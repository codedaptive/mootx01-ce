use super::{command_line_mount_text, MountProvenance};

/// The stderr line for a skipped mount (S-216, S-223), the one format literal
/// for it in this port; the Swift twin is `MountSkipLogLine.text`
/// (`Sources/AriaResident/MountSkipLogLine.swift`):
/// `mootx01 serve: mount '{name}' skipped: {message}; {action}.`
///
/// `name` is the recorded name as recorded, or the `--mount` argument as
/// `command_line_mount_text` renders it; `action` is
/// ``run `mootx01 db unmount {name}` `` or ``remove `--mount {name}` from the command``.
/// A mount both recorded and given by `--mount` is named by its recorded name, and
/// its action is
/// ``run `mootx01 db unmount {name}` and remove `--mount {argument}` from the command``,
/// the argument as `command_line_mount_text` renders it. The prefix is the literal
/// `mootx01`, not the host's banner: `mootx01 serve` is the only host that
/// passes mounts, and both ports print the same line.
pub(super) fn mount_skip_line(provenance: &MountProvenance, message: &str) -> String {
    let (name, action) = match provenance {
        MountProvenance::Recorded { name } => (name.clone(), format!("run `mootx01 db unmount {name}`")),
        MountProvenance::CommandLine { argument, position } => {
            let name = command_line_mount_text(argument, *position);
            let action = format!("remove `--mount {name}` from the command");
            (name, action)
        }
        MountProvenance::RecordedAndCommandLine { name, argument, position } => {
            let argument = command_line_mount_text(argument, *position);
            let action = format!("run `mootx01 db unmount {name}` and remove `--mount {argument}` from the command");
            (name.clone(), action)
        }
    };
    format!("mootx01 serve: mount '{name}' skipped: {message}; {action}.")
}
