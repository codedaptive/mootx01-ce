//! `EstateCoordinator::set_meta`: write one per-estate metadata value. Twin of
//! Swift `GeniusLocusKit.setMeta(in:key:value:)` (Verbs/GeniusLocusKit+setMeta.swift).

use std::collections::HashMap;

use super::{EstateCoordinator, EstateHandle, EstateMountState, GeniusLocusKitError};
use crate::estate_preference_table::EstateSettingKeys;
use crate::glk_emit;
use crate::telemetry::metric_names;

impl EstateCoordinator {
    /// Upsert `value` under `key` in the estate addressed by `handle`. The
    /// checks run in the Swift twin's order: the mount state, then the recall
    /// generation is bumped (so a cached recall never outlives the write),
    /// then the key is refused when it is an estate setting, then the handle
    /// is resolved. Only a write the estate itself fails emits the
    /// `verb_error` metric, tagged with the estate id and verb `set_meta`; the
    /// quiesced, setting-key and stale-handle refusals emit nothing.
    ///
    /// # Errors
    /// `EstateQuiesced` for a quiesced or draining estate; `InvalidManifest`
    /// when `key` is an estate setting, which is written through its own verb;
    /// `EstateNotOpen` for a stale handle; `UnderlyingEstateFailure` carrying
    /// the estate error's text when the write fails.
    pub fn set_meta(&self, handle: &EstateHandle, key: &str, value: &str) -> Result<(), GeniusLocusKitError> {
        if matches!(
            self.mount_states.get(handle),
            Some(EstateMountState::Quiesced | EstateMountState::Draining)
        ) {
            return Err(GeniusLocusKitError::EstateQuiesced { estate_uuid: handle.estate_uuid });
        }
        self.bump_recall_generation(handle);
        if EstateSettingKeys::contains(key) {
            return Err(GeniusLocusKitError::InvalidManifest {
                key: key.to_string(),
                detail: format!("'{key}' is an estate setting; write it through its own verb"),
            });
        }
        self.estate_for(handle)?.set_meta(key, value).map_err(|e| {
            let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
            glk_emit!(metric_names::VERB_ERROR, 1.0, {
                let mut tags = HashMap::new();
                tags.insert("estate_id".to_string(), estate_id);
                tags.insert("verb".to_string(), "set_meta".to_string());
                tags
            });
            GeniusLocusKitError::UnderlyingEstateFailure { reason: e.to_string() }
        })
    }
}
