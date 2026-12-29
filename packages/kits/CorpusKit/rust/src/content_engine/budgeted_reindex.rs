// budgeted_reindex.rs: `CorpusContentEngine` `owned_building_shadows`, `settle_owned_shadows` and `budgeted_reindex`.

use super::*;

impl CorpusContentEngine {
    /// The trainable slot models whose shadow a stopped pass left building, in
    /// slot order. This is the Find step of CORPUSKIT_SPEC B-30. It is the first
    /// step of every reindex entry point, before any budget, cohort, floor or
    /// cancellation check, so a pass that stops early still knows which shadows
    /// it owns. A building shadow of a model that no trainable slot owns is not
    /// returned, so it is never read or changed here.
    pub(super) fn owned_building_shadows(&self) -> CorpusKitResult<Vec<String>> {
        let building = self
            .vector_store
            .building_shadow_generations()
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        Ok(self
            .slots
            .iter()
            .filter(|slot| slot.fresh_basis_blob.is_some())
            .map(|slot| slot.model_id.clone())
            .filter(|model_id| building.contains_key(model_id))
            .collect())
    }

    /// Ends the owned shadows that a pass did not publish (SPEC B-30). It runs on
    /// every exit of a reindex entry point. A model the report lists as completed
    /// was published, so its shadow is serving and nothing is ended for it. On an
    /// `Ok` report, a failing abandon of the unpublished owned shadows is returned
    /// as `StoreUnavailable` in place of the report. On an error the ORIGINAL error
    /// is returned and the abandon's own failure is discarded, the rule
    /// `reindex_impl` follows for its span on every error but a budget stop.
    /// A pass the test-seams kill took is returned untouched, its shadows left
    /// building.
    pub(super) fn settle_owned_shadows(
        &self,
        owned: &[String],
        outcome: CorpusKitResult<crate::CorpusRetrainingReport>,
    ) -> CorpusKitResult<crate::CorpusRetrainingReport> {
        #[cfg(feature = "test-seams")]
        if self.reindex_killed.swap(false, Ordering::AcqRel) {
            return outcome;
        }
        match outcome {
            Err(original_error) => {
                let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
                if !refs.is_empty() {
                    let _ = self.vector_store.abandon_shadow_generation(&refs);
                }
                Err(original_error)
            }
            Ok(report) => {
                let unpublished: Vec<&str> = owned
                    .iter()
                    .filter(|model_id| !report.completed_model_ids.contains(*model_id))
                    .map(String::as_str)
                    .collect();
                if !unpublished.is_empty() {
                    self.vector_store
                        .abandon_shadow_generation(&unpublished)
                        .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
                }
                Ok(report)
            }
        }
    }

    /// The budgeted pass proper. `owned` is the set `owned_building_shadows`
    /// found; `reindex_with_budget_reporting` settles it. The two early returns
    /// below (the document limit and a cancellation) run before any shadow is
    /// begun or resumed.
    pub(super) fn budgeted_reindex(
        &self,
        now_millis: i64,
        budget: &RetrainingBudget,
        progress: &dyn Fn(&crate::CorpusRetrainingProgress),
        owned: &[String],
    ) -> CorpusKitResult<crate::CorpusRetrainingReport> {
        let ids = self.source.active_content_ids_limited(budget.max_documents.saturating_add(1))?;
        let trainable_ids: Vec<String> = self.slots.iter()
            .filter(|slot| slot.fresh_basis_blob.is_some())
            .map(|slot| slot.model_id.clone()).collect();
        if ids.len() > budget.max_documents {
            let reason = crate::RetrainingSkipReason::DocumentLimit {
                actual: ids.len(), limit: budget.max_documents,
            };
            if trainable_ids.is_empty() {
                return Err(CorpusKitError::RetrainingSkipped(reason));
            }
            return Ok(crate::CorpusRetrainingReport {
                completed_model_ids: Vec::new(),
                skipped_model_ids: trainable_ids.into_iter().map(|id| (id, reason.clone())).collect(),
            });
        }
        if let Some(reason) = budget.cancellation_reason() {
            if trainable_ids.is_empty() {
                return Err(CorpusKitError::RetrainingSkipped(reason));
            }
            return Ok(crate::CorpusRetrainingReport {
                completed_model_ids: Vec::new(),
                skipped_model_ids: trainable_ids.into_iter().map(|id| (id, reason.clone())).collect(),
            });
        }
        match self.reindex_impl(now_millis, Some(budget), Some(ids), Some(progress), owned, None, None, &[]) {
            Err(CorpusKitError::RetrainingSkipped(reason)) => Ok(crate::CorpusRetrainingReport {
                completed_model_ids: Vec::new(),
                skipped_model_ids: trainable_ids.into_iter().map(|id| (id, reason.clone())).collect(),
            }),
            result => result,
        }
    }
}
