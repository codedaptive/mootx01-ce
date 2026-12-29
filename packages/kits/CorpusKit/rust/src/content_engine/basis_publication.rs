// basis_publication.rs: the reindex pass's basis publication, for `reindex`,
// the budgeted reindex and the young-basis settle. The trained basis rows
// commit in the same shadow mutation transaction that flips the trainable
// models' generations. Also the in-memory
// restore of the serving bases on every exit that does not publish.

use super::*;
use persistence_kit::RowStore;
use synapsekit::SynapseKitError;

/// Publish attempts when the store refuses as busy. The refusal means another
/// vector call or shadow mutation transaction is open on the store; such calls
/// are usually short, so a few short waits cover it, and a store busy past that
/// is reported as a failed publish.
const PUBLISH_BUSY_ATTEMPTS: u64 = 5;

/// `Busy` is a refusal the store classed as shadow-mutation busy, which the
/// publish retries; `Failed` is returned as it is.
enum PublishFailure {
    Busy,
    Failed(CorpusKitError),
}

fn store_unavailable(error: SynapseKitError) -> CorpusKitError {
    CorpusKitError::StoreUnavailable(format!("{error:?}"))
}

impl CorpusContentEngine {
    /// Ends a reindex pass that did not reach the publish commit. The shadows of
    /// `trainable_model_ids` are abandoned (deleting their rows and keeping each
    /// shadow number as `abandoned`), then the displaced serving providers in
    /// `staged` are restored, whatever the abandon returned, since the vectors
    /// still serving were built under them. A budget stop (`RetrainingSkipped`) returns the
    /// skip report only when the abandon succeeded, else the abandon's error as
    /// `StoreUnavailable` (SPEC B-30): a report over a shadow still building
    /// would hide it. Any other error is returned as it was and the abandon's
    /// failure is discarded; `reindex_with_budget_reporting` retries the owned
    /// shadows on that error.
    pub(super) fn end_unpublished_reindex(
        &self,
        trainable_model_ids: &[String],
        staged: StagedBases,
        original_error: CorpusKitError,
    ) -> CorpusKitResult<crate::CorpusRetrainingReport> {
        let abandoned = if trainable_model_ids.is_empty() {
            Ok(())
        } else {
            let refs: Vec<&str> = trainable_model_ids.iter().map(String::as_str).collect();
            self.vector_store.abandon_shadow_generation(&refs).map(|_| ())
        };
        self.restore_displaced_bases(staged);
        let CorpusKitError::RetrainingSkipped(reason) = original_error else {
            return Err(original_error);
        };
        abandoned.map_err(store_unavailable)?;
        Ok(crate::CorpusRetrainingReport {
            completed_model_ids: Vec::new(),
            skipped_model_ids: trainable_model_ids.iter().cloned()
                .map(|id| (id, reason.clone())).collect(),
        })
    }

    /// The publish commit: one shadow mutation transaction that, for every model
    /// in `model_ids`, refuses unless its registry row is still `building` at
    /// the generation in `generations`, then flips the registry and writes the
    /// basis rows of `staged`. A busy refusal is retried until
    /// `PUBLISH_BUSY_ATTEMPTS` attempts in all have been made (the first try and
    /// up to 4 retries), waiting `10 * attempt` ms before each retry. When every
    /// attempt is refused busy it returns `StoreUnavailable("reindex publish
    /// refused: the shadow mutation boundary stayed busy for 5 attempts")` at
    /// once, with no wait after the last refusal. Resident publication and HNSW
    /// rebuilds are the caller's, after this returns.
    pub(super) fn publish_bases_with_generation(
        &self,
        model_ids: &[String],
        generations: &HashMap<String, i64>,
        staged: &StagedBases,
    ) -> CorpusKitResult<()> {
        let mut attempt = 1;
        loop {
            let outcome = self.vector_store.with_shadow_mutation_transaction(
                |rows| self.publish_body(model_ids, generations, &staged.rows, rows).map_err(PublishFailure::Failed),
                |error| if error.is_shadow_mutation_busy() {
                    PublishFailure::Busy
                } else {
                    PublishFailure::Failed(store_unavailable(error))
                },
            );
            match outcome {
                Ok(()) => return Ok(()),
                Err(PublishFailure::Failed(error)) => return Err(error),
                Err(PublishFailure::Busy) => {
                    #[cfg(feature = "test-seams")]
                    self.publish_busy_refusals.fetch_add(1, Ordering::AcqRel);
                    if attempt == PUBLISH_BUSY_ATTEMPTS {
                        return Err(CorpusKitError::StoreUnavailable(format!(
                            "reindex publish refused: the shadow mutation boundary stayed busy for {attempt} attempts"
                        )));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10 * attempt));
                    attempt += 1;
                }
            }
        }
    }

    fn publish_body(
        &self,
        model_ids: &[String],
        generations: &HashMap<String, i64>,
        staged: &[PersistedBasis],
        rows: &Arc<dyn RowStore>,
    ) -> CorpusKitResult<()> {
        for model_id in model_ids {
            let expected = generations.get(model_id).copied();
            let registry = rows.query("vector_generations", Some(&StoragePredicate::Eq(
                Column::new("vector_generations", "model_id"), TypedValue::Text(model_id.clone()),
            )), &[], Some(1), None).map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
            let building = registry.first().is_some_and(|row| {
                matches!(row.get("shadow_state"), Some(TypedValue::Text(state)) if state == "building")
                    && matches!(row.get("shadow_generation"), Some(TypedValue::Int(g)) if Some(*g) == expected)
            });
            if !building {
                return Err(CorpusKitError::StoreUnavailable(format!(
                    "reindex publish refused: {model_id} no longer holds its building shadow"
                )));
            }
        }
        let refs: Vec<&str> = model_ids.iter().map(String::as_str).collect();
        self.vector_store.publish_shadow_registry_into(&refs, rows).map_err(store_unavailable)?;
        for row in staged {
            self.basis_store.upsert_into(row, rows)?;
        }
        Ok(())
    }
}
