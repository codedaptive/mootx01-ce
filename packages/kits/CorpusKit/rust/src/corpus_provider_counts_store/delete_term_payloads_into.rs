// delete_term_payloads_into.rs: `CorpusProviderCountsStore::delete_term_payloads_into`, the v4 term pair delete.

use super::CorpusProviderCountsStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

impl CorpusProviderCountsStore {
    /// Drop a model's v4 payload rows and clear its dictionary bits. Rows
    /// whose bitmask reaches zero stay — a dead term row is harmless and its
    /// id is reused by the next writer.
    pub fn delete_term_payloads_into(
        &self,
        model_id: &str,
        row_store: &Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<()> {
        let Ok(model) = Self::model_int(model_id) else {
            return Ok(());
        };
        let bit: i64 = 1 << model;
        let model_predicate = StoragePredicate::Eq(
            Column::new("corpus_provider_term_payload", "model_id"),
            TypedValue::Int(model),
        );
        row_store
            .delete("corpus_provider_term_payload", &model_predicate)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let dict_rows = row_store
            .query("corpus_provider_term_dictionary", None, &[], None, None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        for row in &dict_rows {
            let (Some(TypedValue::Int(id)), Some(TypedValue::Text(term)), Some(TypedValue::Int(models))) =
                (row.get("term_id"), row.get("term"), row.get("models"))
            else {
                continue;
            };
            if models & bit != 0 {
                let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
                values.insert("term_id".into(), TypedValue::Int(*id));
                values.insert("term".into(), TypedValue::Text(term.clone()));
                values.insert("models".into(), TypedValue::Int(models & !bit));
                row_store
                    .upsert(
                        "corpus_provider_term_dictionary",
                        values,
                        &["term_id".to_string()],
                    )
                    .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
            }
        }
        Ok(())
    }
}
