//! commands/serve/recorded_mounts_not_applied.rs — `recorded_mounts_not_applied`, whether a serve leaves its recorded mounts out.

use super::mount_set_inputs::MountSetInputs;
use super::recorded_names::recorded_names;

/// Whether an HTTP serve names recorded mounts it does not apply: it is not frozen,
/// but `--db` selects another estate or a transient path, or `--in-memory` is set. The caller
/// prints one notice when this is true. A recorded mount that is the served estate
/// itself does not count.
pub(super) fn recorded_mounts_not_applied(inputs: &MountSetInputs<'_>) -> bool {
    inputs.http
        && !inputs.frozen
        && (!inputs.serve_is_active || inputs.in_memory)
        && recorded_names(inputs).iter().any(|name| *name != inputs.served)
}
