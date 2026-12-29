//! `EstateCoordinator::meta`: read one per-estate metadata value. Twin of
//! Swift `GeniusLocusKit.meta(in:key:)` (Verbs/GeniusLocusKit+meta.swift).

use super::{EstateCoordinator, EstateHandle, GeniusLocusKitError};

impl EstateCoordinator {
    /// The metadata value stored under `key` in the estate addressed by
    /// `handle`, or `None` when the key has never been written. A quiesced or
    /// draining estate still answers: the read checks only that the handle is
    /// open.
    ///
    /// # Errors
    /// `EstateNotOpen` for a stale handle; `UnderlyingEstateFailure` carrying
    /// the estate error's text when the metadata read fails.
    pub fn meta(&self, handle: &EstateHandle, key: &str) -> Result<Option<String>, GeniusLocusKitError> {
        self.estate_for(handle)?
            .meta(key)
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure { reason: e.to_string() })
    }
}
