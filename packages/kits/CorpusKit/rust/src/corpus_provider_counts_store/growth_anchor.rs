// growth_anchor.rs: `CorpusProviderCountsStore::growth_anchor`, the doc/vocab anchor read.

use super::{CorpusProviderCountsStore, CountsGrowthAnchor};
use crate::error::CorpusKitResult;
use persistence_kit::{StorageRow, TypedValue};

impl CorpusProviderCountsStore {
    /// Read the growth anchors (doc/vocab counts) for a provider key. The query
    /// selects the full row (no column list) and the code reads only `doc_count`
    /// and `vocab_size` from it; the counts blob is not deserialized. This is a
    /// persisted-row read.
    pub fn growth_anchor(
        &self,
        model_id: &str,
        model_version: &str,
    ) -> CorpusKitResult<Option<CountsGrowthAnchor>> {
        let rows = self.query_key(model_id, model_version)?;
        Ok(rows.first().and_then(|row| {
            let document_count = match row.get("doc_count") {
                Some(TypedValue::Int(i)) => *i as usize,
                _ => return None,
            };
            let vocab_size = match row.get("vocab_size") {
                Some(TypedValue::Int(i)) => *i as usize,
                _ => return None,
            };
            Some(CountsGrowthAnchor {
                document_count,
                vocab_size,
            })
        }))
    }

    fn query_key(&self, model_id: &str, model_version: &str) -> CorpusKitResult<Vec<StorageRow>> {
        Self::query_key_from(&self.storage.row_store(), model_id, model_version)
    }
}
