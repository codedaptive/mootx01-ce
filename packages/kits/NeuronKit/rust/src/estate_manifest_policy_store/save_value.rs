// estate_manifest_policy_store/save_value.rs
//
// Shared manifest write helper for the manifest-backed policy stores.

use serde::Serialize;

use genius_locus_kit::EstateHandle;

use super::CoordinatorAccess;

/// Encode and upsert a JSON manifest value through GLK `set_meta`.
/// Best-effort: a serialization failure, an unreachable coordinator or a GLK
/// refusal (a quiesced or draining estate among them) is dropped, and the
/// daemon keeps running on its in-memory state.
pub(super) fn save_value<T: Serialize, C: CoordinatorAccess>(
    coord: &C,
    handle: &EstateHandle,
    key: &str,
    value: &T,
) {
    if let Ok(json) = serde_json::to_string(value) {
        let _ = coord.with_coordinator(|c| c.set_meta(handle, key, &json));
    }
}
