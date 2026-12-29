//! `EstateCoordinator::sync_state_token`: Return the canonical sync-status token for
//! `moot_estate_status`.

use super::*;

impl EstateCoordinator {
    /// Return the canonical sync-status token for `moot_estate_status`.
    ///
    /// Reads the registered engine's `state()` method and formats it with
    /// `format_sync_state_token`. Returns `"local-only"` when no engine is
    /// registered — the estate is local-only (no sync configured).
    ///
    /// Vocabulary:
    /// ```text
    /// local-only                              — no engine registered
    /// none (idle)                             — NoSyncEngine disabled
    /// none (enabled, zone: <zone>)            — NoSyncEngine enabled
    /// cloudkit (idle)                         — CloudKit disabled
    /// cloudkit (enabled, zone: <zone>)        — CloudKit enabled
    /// cloudkit (syncing, direction: <d>)      — CloudKit syncing
    /// cloudkit (error: <e>)                   — CloudKit error
    /// federation (idle)                       — Federation disabled
    /// federation (in-process, zone: <zone>)   — Federation enabled (v1.0 in-process)
    /// federation (syncing, direction: <d>)    — Federation syncing
    /// federation (error: <e>)                 — Federation error
    /// ```
    ///
    /// The token `"connected"` is NEVER returned.
    ///
    /// Returns `Err(EstateNotOpen)` if the handle is not in the registry.
    pub fn sync_state_token(
        &self,
        handle: &EstateHandle,
    ) -> Result<String, GeniusLocusKitError> {
        if !self.registry.contains_key(handle) {
            return Err(GeniusLocusKitError::EstateNotOpen {
                estate_uuid: handle.estate_uuid,
            });
        }
        let Some(entry) = self.sync_engines.get(handle) else {
            // No engine registered — estate is local-only (no sync configured).
            return Ok("local-only".to_string());
        };
        let state = entry.engine.state();
        Ok(format_sync_state_token(&state, &entry.backend_name))
    }
}
