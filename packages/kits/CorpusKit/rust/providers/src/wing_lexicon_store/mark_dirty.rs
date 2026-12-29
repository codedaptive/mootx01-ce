//! `WingLexiconStore::mark_dirty`.

use persistence_kit::IsolationLevel;

use super::support::{storage_error, timestamp_millis, transaction_error};
use super::{WingLexiconError, WingLexiconStore};

impl WingLexiconStore {
    pub fn mark_dirty(&self, wing_id: &str, reason: &str, now_secs: i64) -> Result<(), WingLexiconError> {
        let model_id = Self::model_id(wing_id)?;
        let now_millis = timestamp_millis(now_secs)?;
        let (mut state, row) = self.current(&model_id)?;
        if state.dirty && state.reason.as_deref() == Some(reason) { return Ok(()); }
        state.dirty = true;
        if state.reason.as_deref() != Some("workLimit") {state.reason = Some(reason.into());}
        let covered = row.map_or(0, |r| r.document_count);
        let mut block = |tx: &dyn persistence_kit::StorageTransaction| {
            self.save(&state, &model_id, covered, now_millis, &tx.row_store()).map_err(transaction_error)
        };
        self.storage.transaction(IsolationLevel::Serializable, &mut block).map_err(storage_error)
    }
}
