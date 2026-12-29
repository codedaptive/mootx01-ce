use super::corpus_merkle_root_value;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{RowStore, TypedValue};
use std::collections::BTreeMap;

/// Insert and scrub roll up through the transaction handle so the root
/// reflects the chunks written in that same transaction.
pub(crate) fn rollup_corpus_merkle_root(source_id: &str, rows: &dyn RowStore) -> CorpusKitResult<()> {
    let root = corpus_merkle_root_value(source_id, rows)?;
    let mut values = BTreeMap::new();
    values.insert("source_id".into(), TypedValue::Text(source_id.to_string()));
    values.insert("merkle_root".into(), root);
    rows.upsert("corpus_metadata", values, &["source_id".to_string()])
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
    Ok(())
}
