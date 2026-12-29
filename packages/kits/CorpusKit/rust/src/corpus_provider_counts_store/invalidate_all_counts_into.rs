use super::INVALIDATED_COUNTS_SENTINEL;
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{RowStore, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

pub fn invalidate_all_counts_into(row_store: &Arc<dyn RowStore>) -> CorpusKitResult<()> {
    row_store
        .delete("corpus_provider_vocab", &StoragePredicate::IsTrue)
        .map_err(|e| store_unavailable("corpus counts invalidation: vocabulary", e))?;
    row_store
        .update(
            "corpus_provider_counts",
            BTreeMap::from([("counts".into(), TypedValue::Blob(INVALIDATED_COUNTS_SENTINEL.to_vec()))]),
            &StoragePredicate::IsTrue,
        )
        .map_err(|e| store_unavailable("corpus counts invalidation: counts", e))?;
    Ok(())
}
