// load.rs: `BasisStore::load` and `load_from`, the reassembly of a basis from its parts.

use super::{decode_trained_at_secs, BasisStore, PersistedBasis};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{Column, IsolationLevel, OrderClause, RowStore, StoragePredicate, TypedValue};
use std::sync::Arc;

impl BasisStore {
    /// Load the persisted basis, or `None` if no rows exist or returned rows lack
    /// usable first-part metadata or any basis blob. Storage query failures remain
    /// `StoreUnavailable`, including physical timestamp decoding before row delivery.
    ///
    /// Queries all part rows in part_index ascending order and concatenates
    /// their `basis` columns. Metadata (trained_at, trained_chunk_count) is
    /// taken from the first part row — all parts carry identical metadata.
    pub fn load(
        &self,
        model_id: &str,
        model_version: &str,
    ) -> CorpusKitResult<Option<PersistedBasis>> {
        let mut loaded = Ok(None);
        self.storage
            .transaction(IsolationLevel::ReadCommitted, &mut |txn| {
                loaded = self.load_from(model_id, model_version, &txn.row_store());
                Ok(())
            })
            .map_err(|e| store_unavailable("basis load", e))?;
        loaded
    }

    /// Reassemble the basis in the caller's transactional view, without a separate transaction.
    pub(crate) fn load_from(
        &self,
        model_id: &str,
        model_version: &str,
        row_store: &Arc<dyn RowStore>,
    ) -> CorpusKitResult<Option<PersistedBasis>> {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("corpus_provider_basis", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("corpus_provider_basis", "model_version"),
                TypedValue::Text(model_version.to_string()),
            ),
        ]);
        // Load all part rows ordered by part_index ascending so concatenation
        // yields the correct byte order.
        let order_by = [OrderClause::ascending(Column::new(
            "corpus_provider_basis",
            "part_index",
        ))];
        let rows = row_store
            .query("corpus_provider_basis", Some(&predicate), &order_by, None, None)
            .map_err(|e| store_unavailable("basis load", e))?;

        let first = match rows.first() {
            Some(r) => r,
            None => return Ok(None),
        };

        // Read metadata from the first part row (all parts carry the same values).
        let stored_model_id = match first.get("model_id") {
            Some(TypedValue::Text(s)) => s.clone(),
            _ => return Ok(None),
        };
        let stored_model_version = match first.get("model_version") {
            Some(TypedValue::Text(s)) => s.clone(),
            _ => return Ok(None),
        };
        let trained_at_secs = match decode_trained_at_secs(first.get("trained_at")) {
            Some(s) => s,
            // A missing or malformed trained_at is a data-integrity failure.
            None => return Ok(None),
        };
        let trained_chunk_count = match first.get("trained_chunk_count") {
            Some(TypedValue::Int(i)) => *i as usize,
            _ => return Ok(None),
        };

        // Concatenate all part blobs in ascending part_index order.
        let mut assembled = Vec::new();
        for row in &rows {
            match row.get("basis") {
                Some(TypedValue::Blob(b)) => assembled.extend_from_slice(b),
                // A missing or malformed basis column on any part is a
                // data-integrity failure — the reassembled basis would be truncated.
                _ => return Ok(None),
            }
        }

        Ok(Some(PersistedBasis {
            model_id: stored_model_id,
            model_version: stored_model_version,
            basis: assembled,
            trained_at_secs,
            trained_chunk_count,
        }))
    }
}
