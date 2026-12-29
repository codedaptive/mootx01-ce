// owed_erasure_cleanup.rs: Identify covered chunks and derived rows still due for erasure.

use super::Corpus;
use crate::bundle_store::covered_source_chunk_ids_in;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{with_transaction, IsolationLevel};
use std::collections::BTreeSet;
use uuid::Uuid;

type Cleanup = (BTreeSet<Uuid>, BTreeSet<String>, BTreeSet<(String, String)>);

impl Corpus {
    /// Probe only sources named by erasures and derived rows named by their
    /// covered chunks. The reverse map needs every covered id, even on retry.
    /// Undecodable vectors rows of covered chunks are deleted in the same
    /// serializable transaction as the `vector_positions` read, so that read never
    /// meets a row it cannot decode; the deleted count is not logged.
    pub(super) fn owed_erasure_cleanup(&self) -> CorpusKitResult<Cleanup> {
        let rows = self.storage.row_store();
        let mut covered = BTreeSet::new();
        for (source, frontier) in crate::erasure_store::folded_in(rows.as_ref())? {
            covered.extend(covered_source_chunk_ids_in(rows.as_ref(), &source, frontier)?);
        }
        if covered.is_empty() {
            return Ok(Cleanup::default());
        }
        // Both ports' canonical UUID spellings can occur in derived string keys.
        let spellings: Vec<_> = covered.iter().flat_map(|id| {
            [id.to_string(), id.to_string().to_ascii_uppercase()]
        }).collect();
        let mut stored = None;
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let rows = txn.row_store();
                self.vector_store.delete_undecodable_vectors(&spellings, rows.as_ref())
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
                stored = Some(self.vector_store.vector_positions(&spellings, rows.as_ref())
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?);
                Ok(())
            },
            |e| CorpusKitError::StoreUnavailable(format!("owed erasure cleanup transaction: {e:?}")),
        )?;
        let models: BTreeSet<_> = self.slots.iter().map(|slot| &slot.model_id).collect();
        let vectors = stored
            .unwrap_or_default()
            .into_iter()
            .filter(|key| models.contains(&key.model_id))
            .map(|key| (key.item_id, key.model_id))
            .collect();
        Ok((covered, self.inverted_index.indexed_item_ids(&spellings)?, vectors))
    }
}
