use super::*;

/// Reclaim the vector rows nothing serves at schema 20 on `storage`, through
/// the storage's shared vector store (`VectorStore::shared_for`, no sidecar),
/// then VACUUM when anything was deleted. Returns `(retired-family rows,
/// non-serving rows, bytes returned to the filesystem)`. A storage with
/// nothing to reclaim returns zeros and runs no VACUUM. Idempotent.
///
/// The shared lookup is the step that can refuse: a live store on this storage
/// opened with a sidecar makes it fail with the registry's mismatch, and
/// nothing is deleted. `retired_model_ids` is the set to retire; the shipped
/// set is `RETIRED_DENSE_FAMILY_MODEL_IDS`. This function neither opens the
/// storage nor declares the vector schema: the caller passes a storage it
/// already has open. `run_vector_reclaim` gets that storage from a
/// `SqliteDrawerStore`, opened after the maintenance registry step.
pub(crate) fn reclaim_vector_rows(
    storage: std::sync::Arc<dyn persistence_kit::Storage>,
    retired_model_ids: &[&str],
) -> Result<(usize, usize, i64), StepCause> {
    use synapsekit::VectorStore;

    let vectors = VectorStore::shared_for(std::sync::Arc::clone(&storage), None)
        .map_err(StepCause::owner_debug)?;
    let (retired, non_serving) = vectors
        .reclaim_retired_vector_rows(retired_model_ids)
        .map_err(StepCause::owner_debug)?;
    let mut reclaimed_bytes = 0i64;
    if retired + non_serving > 0 {
        reclaimed_bytes = storage
            .perform_maintenance(None, None)
            .map_err(StepCause::owner_debug)?
            .reclaimed_bytes;
    }
    Ok((retired, non_serving, reclaimed_bytes))
}
