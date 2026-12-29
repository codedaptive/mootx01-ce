//! `EstateCoordinator::add_whole_diary_entry(handle, entry)`: store a
//! caller-built diary entry as given. It takes no instant: the Rust
//! coordinator builds its stores at open, so no clock seed is needed. Rust
//! counterpart of Swift `GeniusLocusKit.addDiaryEntry(in:_:now:)`
//! (Brain/GeniusLocusKit+addDiaryEntry.swift), which takes an instant.

use locus_kit::diary_entry::DiaryEntry;

use super::{remap, EstateCoordinator, EstateHandle, VerbDispatchError};

impl EstateCoordinator {
    /// Store `entry` in the estate addressed by `handle` with its own id and
    /// every field as given, except that an empty `embedding_model_id` is
    /// stored as `"no-embedding"`. A quiesced or draining estate still
    /// accepts the entry: the write checks only that the handle is open.
    ///
    /// # Errors
    /// `VerbDispatchError::EstateNotOpen` for a stale handle;
    /// `VerbDispatchError::Verb` when the store refuses the entry (a
    /// duplicate id among them).
    pub fn add_whole_diary_entry(&self, handle: &EstateHandle, entry: &DiaryEntry) -> Result<(), VerbDispatchError> {
        let estate = self
            .estate_for(handle)
            .map_err(|_| VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        let mut stored = entry.clone();
        if stored.embedding_model_id.is_empty() {
            stored.embedding_model_id = "no-embedding".to_string();
        }
        estate
            .add_diary_entry(&stored)
            .map_err(|e| VerbDispatchError::from(remap("addDiaryEntry", "", e)))
    }
}
