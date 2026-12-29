//! `ScopedLsaIndex::build_wing_lsa` and the owned build it settles.

use crate::lsa::{LsaProvider, LSA_DEFAULT_RANK, LSA_PROJECTION_SEED};
use crate::scoped_lsa_max_cells::{matrix_fits, max_cells};
use corpus_kit::basis_store::PersistedBasis;
use corpus_kit::content::content_digest_bytes;
use corpus_kit::corpus_provider_counts_store::{PersistedCounts, PersistedCountsReference};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::HashSet;
use synapsekit::{VectorPayload, VectorPayloadInput};

use super::super::{owned_building_generation, settle_owned_shadow};
use super::super::{ScopedBuildReport, ScopedBuildRequest, ScopedLsaDocument};
use super::ScopedLsaIndex;

impl ScopedLsaIndex {
    /// Builds the wing's LSA generation. Every exit that does not publish ends the
    /// building shadow of the wing's model (SPEC B-30), so a refused, cancelled or
    /// failed build leaves the serving generation where it was. A shadow that a
    /// stopped build left open is resumed, not begun again, when this build publishes.
    pub fn build_wing_lsa<F>(
        &self, request: &ScopedBuildRequest, cohort: &[ScopedLsaDocument],
        still_current: F,
    ) -> Result<ScopedBuildReport, String>
    where F: FnMut() -> Result<bool, String> {
        let model_id = Self::model_id(&request.wing_id)?;
        let outcome = self.build_wing_lsa_owned(model_id.clone(), request, cohort, still_current);
        settle_owned_shadow(&self.vectors, &model_id, outcome, |report| report.completed)
    }

    /// The wing build proper. It may return early on any path without ending its
    /// shadow: `build_wing_lsa` settles that, so no early return here can leak one.
    fn build_wing_lsa_owned<F>(
        &self, model_id: String, request: &ScopedBuildRequest, cohort: &[ScopedLsaDocument],
        mut still_current: F,
    ) -> Result<ScopedBuildReport, String>
    where F: FnMut() -> Result<bool, String> {
        // The Find step of CORPUSKIT_SPEC B-30: the first statement, before the
        // budget, matrix and cancellation checks.
        let resumable = owned_building_generation(&self.vectors, &model_id)?;
        let old = self.serving_generation(&model_id)?;
        let old_generation = if old > 0 {
            self.basis.load(&Self::basis_key(&model_id, old), "1.1.0")
                .map_err(|e| e.to_string())?.map(|row| content_digest_bytes(&row.basis))
        } else { None };
        let refused = |reason: &str| ScopedBuildReport {
            requested: cohort.len(), covered: 0,
            old_generation: old_generation.clone(), new_generation: None,
            completed: false, reason: Some(reason.to_string()),
        };
        if cohort.len() > request.max_documents { return Ok(refused("work_budget")); }
        if !still_current()? { return Ok(refused("changed_or_cancelled")); }
        let mut ordered = cohort.to_vec();
        ordered.sort_by(|a, b| a.id.cmp(&b.id));
        let vocabulary_size = ordered.iter().flat_map(|document|
            corpus_kit::default_keyword_tokens(&document.text)).collect::<HashSet<_>>().len();
        if !matrix_fits(ordered.len(), vocabulary_size, max_cells()) {
            return Ok(refused("full_vocabulary_matrix_budget"));
        }
        let mut provider = LsaProvider::with_parameters(
            &model_id, "1.1.0", LSA_DEFAULT_RANK, 30, LSA_PROJECTION_SEED,
        ).with_vocabulary_limit(vocabulary_size);
        for document in &ordered { provider.train(&document.text); }
        provider.finalize();
        let basis_blob = provider.serialize_basis();
        let basis_digest = content_digest_bytes(&basis_blob);
        let payloads: Vec<VectorPayloadInput> = ordered.iter().enumerate().filter_map(|(index, document)| {
            let vector = provider.document_embedding(index)?;
            if vector.is_empty() { return None; }
            Some(VectorPayloadInput {
                item_id: document.id.clone(), vector_index: 1,
                payload: VectorPayload::from_f32(&vector), model_id: model_id.clone(),
                model_version: "1.1.0".into(), filed_at_ms: request.now_millis,
            })
        }).collect();
        if !still_current()? { return Ok(refused("changed_or_cancelled")); }
        // Resume the shadow that a stopped build left at G, or begin a new one (SPEC B-30).
        let shadow = match resumable {
            Some(generation) => generation,
            None => {
                let allocated = self.vectors.begin_shadow_generation(&[&model_id]).map_err(|e| format!("{e:?}"))?;
                *allocated.get(&model_id).ok_or("shadow generation missing")?
            }
        };
        let key = Self::basis_key(&model_id, shadow);
        // A failure from here on returns through `?`, and build_wing_lsa ends the shadow.
        (|| -> Result<(), String> {
            // A stopped build left rows under this key for a cohort that may no longer be
            // current. Delete them before the writes, so the references and the coverage
            // under <model>@G describe exactly this cohort.
            let row_store = self.storage.row_store();
            self.counts.delete_references_into(&key, "1.1.0", &row_store).map_err(|e| e.to_string())?;
            row_store.delete("corpus_provider_coverage", &StoragePredicate::Eq(
                Column::new("corpus_provider_coverage", "model_id"),
                TypedValue::Text(key.clone()),
            )).map_err(|e| e.to_string())?;
            self.basis.upsert(&PersistedBasis {
                model_id: key.clone(), model_version: "1.1.0".into(),
                basis: basis_blob, trained_at_secs: request.now_millis / 1000,
                trained_chunk_count: ordered.len(),
            }).map_err(|e| e.to_string())?;
            self.counts.upsert(&PersistedCounts {
                model_id: key.clone(), model_version: "1.1.0".into(),
                counts: provider.serialize_counts(), document_count: provider.document_count(),
                vocab_size: provider.vocabulary_size(), updated_at_millis: request.now_millis,
            }).map_err(|e| e.to_string())?;
            self.vectors.replace_model_vectors(&model_id, &payloads).map_err(|e| format!("{e:?}"))?;
            for document in &ordered {
                self.counts.upsert_reference_into(&PersistedCountsReference {
                    model_id: key.clone(), model_version: "1.1.0".into(),
                    content_id: document.id.clone(), revision: document.revision,
                    digest: document.digest.clone(), updated_at_millis: request.now_millis,
                    flags: 0, growth_term_digests: Vec::new(),
                }, &row_store).map_err(|e| e.to_string())?;
            }
            let coverage: Vec<_> = payloads.iter().map(|row| (
                row.item_id.clone(), key.clone(), basis_digest.clone(),
            )).collect();
            self.coverage.mark_covered(&coverage, request.now_millis).map_err(|e| e.to_string())?;
            Ok(())
        })()?;
        if !still_current()? { return Ok(refused("changed_or_cancelled")); }
        self.vectors.publish_shadow_generation(&[&model_id]).map_err(|e| format!("{e:?}"))?;
        Ok(ScopedBuildReport {
            requested: ordered.len(), covered: payloads.len(), old_generation,
            new_generation: Some(basis_digest), completed: true,
            reason: (payloads.len() != ordered.len()).then(|| "degenerate_documents".into()),
        })
    }
}
