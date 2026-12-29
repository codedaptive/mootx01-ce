// estate_manifest_policy_store/try_load_value.rs
//
// Manifest read helper that tells a failed read from an absent value.

use serde::de::DeserializeOwned;

use genius_locus_kit::EstateHandle;

use crate::dreaming_cycle::DreamingPolicyLoadError;

use super::CoordinatorAccess;

/// Decode a JSON manifest value by key, read through GLK `meta`.
///
/// - An unreachable coordinator (a poisoned lock) returns
///   `Err(CoordinatorPoisoned)`.
/// - A GLK `meta` error returns `Err(Glk(error))`, unchanged.
/// - An absent key returns `Ok(None)`.
/// - A present-but-undecodable value returns `Ok(None)` (fail-soft, as
///   Swift's `try?` decode in `EstateManifestPolicyStore.swift`): the daemon
///   falls back to its defaults rather than failing on a value written by a
///   newer schema.
pub(super) fn try_load_value<T: DeserializeOwned, C: CoordinatorAccess>(
    coord: &C,
    handle: &EstateHandle,
    key: &str,
) -> Result<Option<T>, DreamingPolicyLoadError> {
    let json = coord
        .with_coordinator(|c| c.meta(handle, key))
        .ok_or(DreamingPolicyLoadError::CoordinatorPoisoned)?
        .map_err(DreamingPolicyLoadError::Glk)?;
    Ok(json.and_then(|json| serde_json::from_str(&json).ok()))
}
