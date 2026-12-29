// replace_term_payloads_into.rs: `CorpusProviderCountsStore::replace_term_payloads_into`, the v4 term pair write.

use super::CorpusProviderCountsStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

impl CorpusProviderCountsStore {
    /// Replace the stored per-term payloads for a model (v4), maintaining the
    /// term dictionary. Term ids are allocated explicitly as max(term_id)+n —
    /// deterministic.
    pub fn replace_term_payloads_into(
        &self,
        model_id: &str,
        terms: &[(String, Vec<u8>)],
        row_store: &Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<()> {
        let model = Self::model_int(model_id)?;
        let bit: i64 = 1 << model;

        // Load the dictionary once: term → (term_id, models bitmask).
        let mut dict: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        let mut max_id: i64 = 0;
        let dict_rows = row_store
            .query("corpus_provider_term_dictionary", None, &[], None, None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        for row in &dict_rows {
            let (Some(TypedValue::Int(id)), Some(TypedValue::Text(term)), Some(TypedValue::Int(models))) =
                (row.get("term_id"), row.get("term"), row.get("models"))
            else {
                continue;
            };
            dict.insert(term.clone(), (*id, *models));
            max_id = max_id.max(*id);
        }

        // Replace this model's payload generation (delete-then-insert, same
        // idiom as replace_vocab_into).
        let model_predicate = StoragePredicate::Eq(
            Column::new("corpus_provider_term_payload", "model_id"),
            TypedValue::Int(model),
        );
        row_store
            .delete("corpus_provider_term_payload", &model_predicate)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;

        for (term, vector) in terms {
            let term_id: i64 = match dict.get(term).copied() {
                Some((id, models)) => {
                    if models & bit == 0 {
                        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
                        values.insert("term_id".into(), TypedValue::Int(id));
                        values.insert("term".into(), TypedValue::Text(term.clone()));
                        values.insert("models".into(), TypedValue::Int(models | bit));
                        row_store
                            .upsert(
                                "corpus_provider_term_dictionary",
                                values,
                                &["term_id".to_string()],
                            )
                            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
                        dict.insert(term.clone(), (id, models | bit));
                    }
                    id
                }
                None => {
                    max_id += 1;
                    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
                    values.insert("term_id".into(), TypedValue::Int(max_id));
                    values.insert("term".into(), TypedValue::Text(term.clone()));
                    values.insert("models".into(), TypedValue::Int(bit));
                    row_store
                        .upsert(
                            "corpus_provider_term_dictionary",
                            values,
                            &["term_id".to_string()],
                        )
                        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
                    dict.insert(term.clone(), (max_id, bit));
                    max_id
                }
            };
            let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
            values.insert("model_id".into(), TypedValue::Int(model));
            values.insert("term_id".into(), TypedValue::Int(term_id));
            values.insert("vector".into(), TypedValue::Blob(vector.clone()));
            row_store
                .upsert(
                    "corpus_provider_term_payload",
                    values,
                    &["model_id".to_string(), "term_id".to_string()],
                )
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        }
        Ok(())
    }
}
