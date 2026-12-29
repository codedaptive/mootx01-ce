// load.rs: the counts row load, on the store's handle or the caller's, and its row decoder.

use super::{decode_updated_at_millis, CorpusProviderCountsStore, PersistedCounts};
use crate::error::CorpusKitResult;
use persistence_kit::{StorageRow, TypedValue};
use std::sync::Arc;

impl CorpusProviderCountsStore {
    /// Load the full persisted counts for a provider key, or `None` if none.
    pub fn load(
        &self,
        model_id: &str,
        model_version: &str,
    ) -> CorpusKitResult<Option<PersistedCounts>> {
        Self::load_from(&self.storage.row_store(), model_id, model_version)
    }

    /// Load the persisted counts for a provider key through a caller-supplied
    /// row store, or `None` when no row exists for this key.
    ///
    /// `load` delegates here using the store's own handle for standalone reads.
    /// The flush guard in `persist_counts_into` calls this with the caller's
    /// transaction handle so the precondition check sees writes already made
    /// in that same transaction.
    pub(crate) fn load_from(
        row_store: &Arc<dyn persistence_kit::RowStore>,
        model_id: &str,
        model_version: &str,
    ) -> CorpusKitResult<Option<PersistedCounts>> {
        let rows = Self::query_key_from(row_store, model_id, model_version)?;
        Ok(rows.first().and_then(decode_counts))
    }
}

/// Decode a counts row, tolerant of BOTH the semantic `Timestamp(i64)` form a
/// migrate-aware connection returns AND the raw `Text` ISO8601 form a fresh
/// connection returns on read — the same primitive-tolerance discipline
/// `basis_store::decode_trained_at_secs` uses, so maintained counts are not silently
/// dropped on reopen. A row failing any field match yields `None`.
fn decode_counts(row: &StorageRow) -> Option<PersistedCounts> {
    let model_id = match row.get("model_id") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return None,
    };
    let model_version = match row.get("model_version") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return None,
    };
    let counts = match row.get("counts") {
        Some(TypedValue::Blob(b)) => b.clone(),
        _ => return None,
    };
    let document_count = match row.get("doc_count") {
        Some(TypedValue::Int(i)) => *i as usize,
        _ => return None,
    };
    let vocab_size = match row.get("vocab_size") {
        Some(TypedValue::Int(i)) => *i as usize,
        _ => return None,
    };
    let updated_at_millis = decode_updated_at_millis(row.get("updated_at"))?;
    Some(PersistedCounts {
        model_id,
        model_version,
        counts,
        document_count,
        vocab_size,
        updated_at_millis,
    })
}
