//! commands/serve/applied_recorded_names.rs — `applied_recorded_names`, the recorded mounts this serve applies.

use super::mount_set_inputs::MountSetInputs;
use super::recorded_names::recorded_names;

/// The recorded mounts this serve applies: all of them on a serve of the active
/// estate on disk (`serve_is_active` and not `--in-memory`), none otherwise. A serve
/// that does not apply them (`--db` selecting another estate or a transient path,
/// `--in-memory`) has a mount
/// in its set only because `--mount` names it. `serve_mount_names` puts these names in
/// the set and `mount_recovery` calls a mount recorded only when it is one of them.
pub(super) fn applied_recorded_names<'a>(inputs: &MountSetInputs<'a>) -> Vec<&'a str> {
    if inputs.serve_is_active && !inputs.in_memory {
        recorded_names(inputs)
    } else {
        Vec::new()
    }
}
