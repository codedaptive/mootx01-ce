//! commands/serve/serve_mount_names.rs — `serve_mount_names`, the mounted estates a serve opens beside the served one.

use super::mount_set_inputs::MountSetInputs;
use super::applied_recorded_names::applied_recorded_names;

/// The mounted estates a serve opens beside the served one, in set order. The set
/// is the recorded mounts when this serve applies them, then the `--mount` names,
/// with each name kept at its first occurrence and the served estate's own name
/// dropped. Recorded mounts apply only to an HTTP serve that is not frozen, is on
/// the active estate, and is not `--in-memory`. A stdio or frozen serve mounts
/// nothing, and recorded mounts are ignored without a word. Pure: it opens nothing.
pub(super) fn serve_mount_names(inputs: &MountSetInputs<'_>) -> Vec<String> {
    if !inputs.http || inputs.frozen {
        return Vec::new();
    }
    let mut ordered: Vec<&str> = applied_recorded_names(inputs);
    ordered.extend(inputs.argv.iter().map(String::as_str));
    let mut set: Vec<String> = Vec::new();
    for name in ordered {
        if name != inputs.served && !set.iter().any(|kept| kept.as_str() == name) {
            set.push(name.to_owned());
        }
    }
    set
}
