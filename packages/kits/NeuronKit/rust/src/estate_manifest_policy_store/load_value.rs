// estate_manifest_policy_store/load_value.rs
//
// Shared manifest read helper for the manifest-backed policy stores.

use serde::de::DeserializeOwned;

use genius_locus_kit::EstateHandle;

use super::CoordinatorAccess;

/// Decode a JSON manifest value by key, read through GLK `meta`. A
/// present-but-undecodable value returns `None` (fail-soft: the daemon falls
/// back to its defaults rather than failing on a value written by a newer
/// schema). A GLK error or an unreachable coordinator also yields `None`;
/// `try_load_value` is the sibling that tells a failed read from an absent
/// value.
pub(super) fn load_value<T: DeserializeOwned, C: CoordinatorAccess>(
    coord: &C,
    handle: &EstateHandle,
    key: &str,
) -> Option<T> {
    let json = coord.with_coordinator(|c| c.meta(handle, key))?.ok().flatten()?;
    serde_json::from_str(&json).ok()
}
