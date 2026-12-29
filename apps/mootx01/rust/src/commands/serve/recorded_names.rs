//! commands/serve/recorded_names.rs — `recorded_names`, the catalog's recorded mounts.

use super::mount_set_inputs::MountSetInputs;

/// The recorded mounts: the catalog's mounted list without the active estate.
pub(super) fn recorded_names<'a>(inputs: &MountSetInputs<'a>) -> Vec<&'a str> {
    inputs.mounted.iter().map(String::as_str).filter(|name| *name != inputs.active).collect()
}
