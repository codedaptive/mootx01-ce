// coverage_reads.rs: `CorpusProviderCoverageStore` covered-set, covered-count and per-content coverage reads.

use super::CorpusProviderCoverageStore;
use crate::content::CorpusContentId;
use crate::error::CorpusKitError;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

impl CorpusProviderCoverageStore {
    /// Content IDs covered by `model_id` under EXACTLY `basis_digest`.
    /// Rows under a different digest are stale coverage and excluded, so
    /// the caller's missing-set arithmetic re-covers them.
    pub fn covered_content_ids(
        &self,
        model_id: &str,
        basis_digest: &str,
    ) -> Result<HashSet<CorpusContentId>, CorpusKitError> {
        self.covered_content_ids_from(model_id, basis_digest, &self.storage.row_store())
    }

    /// Read the content IDs covered under the exact model and digest through the caller's rows.
    pub(crate) fn covered_content_ids_from(
        &self,
        model_id: &str,
        basis_digest: &str,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<HashSet<CorpusContentId>, CorpusKitError> {
        let rows = rows.query(
            "corpus_provider_coverage",
            Some(&StoragePredicate::Eq(
                Column::new("corpus_provider_coverage", "model_id"),
                TypedValue::Text(model_id.to_string()),
            )),
            &[],
            None,
            None,
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut out = HashSet::with_capacity(rows.len());
        for row in rows {
            let (Some(TypedValue::Text(id)), Some(TypedValue::Text(digest))) =
                (row.get("content_id"), row.get("basis_digest"))
            else {
                continue;
            };
            if digest == basis_digest {
                out.insert(id.clone());
            }
        }
        Ok(out)
    }

    /// Count of content IDs covered by `model_id` under `basis_digest` —
    /// the verification-gate figure.
    pub fn covered_count(
        &self,
        model_id: &str,
        basis_digest: &str,
    ) -> Result<usize, CorpusKitError> {
        self.covered_count_from(model_id, basis_digest, &self.storage.row_store())
    }

    /// Count distinct covered content IDs under the exact model and digest through the caller's rows.
    pub(crate) fn covered_count_from(
        &self,
        model_id: &str,
        basis_digest: &str,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<usize, CorpusKitError> {
        Ok(self.covered_content_ids_from(model_id, basis_digest, rows)?.len())
    }

    /// This content's coverage rows (model_id → basis_digest).
    pub fn coverage_for(
        &self,
        content_id: &str,
    ) -> Result<HashMap<String, String>, CorpusKitError> {
        self.coverage_for_from(content_id, &self.storage.row_store())
    }

    /// Read a content ID's model-to-digest coverage map through the caller's rows.
    pub(crate) fn coverage_for_from(
        &self,
        content_id: &str,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<HashMap<String, String>, CorpusKitError> {
        let rows = rows.query(
            "corpus_provider_coverage",
            Some(&StoragePredicate::Eq(
                Column::new("corpus_provider_coverage", "content_id"),
                TypedValue::Text(content_id.to_string()),
            )),
            &[],
            None,
            None,
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut out = HashMap::new();
        for row in rows {
            let (Some(TypedValue::Text(model)), Some(TypedValue::Text(digest))) =
                (row.get("model_id"), row.get("basis_digest"))
            else {
                continue;
            };
            out.insert(model.clone(), digest.clone());
        }
        Ok(out)
    }
}
