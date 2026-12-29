// load_term_payloads.rs: the v4 term pair reads.

use super::CorpusProviderCountsStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

impl CorpusProviderCountsStore {
    /// Every stored term/vector pair for a model from the v4 pair. EMPTY when
    /// the model has no v4 rows or the estate predates v4 — callers fall back,
    /// never read empty as "empty vocabulary".
    pub fn load_term_payloads(
        &self,
        model_id: &str,
    ) -> CorpusKitResult<Vec<(String, Vec<u8>)>> {
        self.load_term_payloads_from(model_id, &self.storage.row_store())
    }

    /// Read both v4 payloads and their dictionary through the same caller row handle.
    pub(crate) fn load_term_payloads_from(
        &self,
        model_id: &str,
        row_store: &Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<Vec<(String, Vec<u8>)>> {
        let Ok(model) = Self::model_int(model_id) else {
            return Ok(Vec::new());
        };
        let payload_predicate = StoragePredicate::Eq(
            Column::new("corpus_provider_term_payload", "model_id"),
            TypedValue::Int(model),
        );
        let payload_rows = row_store
            .query("corpus_provider_term_payload", Some(&payload_predicate), &[], None, None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        if payload_rows.is_empty() {
            return Ok(Vec::new());
        }

        // Join-free: dictionary filtered by this model's bit, id → term.
        let bit: i64 = 1 << model;
        let mut term_by_id: BTreeMap<i64, String> = BTreeMap::new();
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
                term_by_id.insert(*id, term.clone());
            }
        }

        Ok(payload_rows
            .iter()
            .filter_map(|row| {
                let id = match row.get("term_id") {
                    Some(TypedValue::Int(i)) => *i,
                    _ => return None,
                };
                let vector = match row.get("vector") {
                    Some(TypedValue::Blob(b)) => b.clone(),
                    _ => return None,
                };
                term_by_id.get(&id).map(|term| (term.clone(), vector))
            })
            .collect())
    }
}
