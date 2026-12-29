// release_retained_shared_rows.rs: `CorpusContentEngine` `release_retained_shared_rows`.

use super::*;
use persistence_kit::{with_transaction, IsolationLevel};

impl CorpusContentEngine {
    /// Delete decodable stored positions only in released families. A foreign claim
    /// keeps its rows and the retained bit, so repeated sweeps must not issue
    /// empty deletes. Clear the bit once no family is shared.
    /// Undecodable vectors rows of the retained ids are deleted whatever their
    /// family, in the same serializable transaction as the positions read; the
    /// deleted count is not logged.
    pub(super) fn release_retained_shared_rows(&self) -> CorpusKitResult<()> {
        let ids = self.index_state.shared_rows_retained_content_ids()?;
        if ids.is_empty() {
            return Ok(());
        }
        let shared = self.shared_representation_families()?;
        let mut unit_keys: BTreeSet<String> = BTreeSet::new();
        for id in &ids {
            unit_keys.extend(self.unit_keys(id)?);
        }
        let mut vector_keys = self.derived_vector_keys(&unit_keys, &shared);
        let keys: Vec<_> = unit_keys.into_iter().collect();
        let mut stored = None;
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let rows = txn.row_store();
                self.vector_store.delete_undecodable_vectors(&keys, rows.as_ref())
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
                stored = Some(self.vector_store.vector_positions(&keys, rows.as_ref())
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?);
                Ok(())
            },
            |e| CorpusKitError::StoreUnavailable(format!("release retained shared rows transaction: {e:?}")),
        )?;
        let stored = stored.unwrap_or_default();
        vector_keys.retain(|key| stored.contains(key));
        if !vector_keys.is_empty() {
            self.vector_store.delete_vectors(&vector_keys)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        }
        if shared.is_empty() {
            self.index_state.clear_shared_rows_retained(&ids)?;
        }
        Ok(())
    }
}
