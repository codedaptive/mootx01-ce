//! `settle_owned_shadow`.

use synapsekit::VectorStore;

/// Ends the building shadow of `model_id` unless the owning build published it
/// (SPEC B-30). Every exit of a build that owns the model passes through here.
/// A completed build leaves the shadow alone. A refused or cancelled build
/// abandons it, and an abandon failure there is returned. An error abandons it
/// too and returns the ORIGINAL error, so an abandon failure never hides the
/// cause. Abandon is a no-op when no building shadow is open, so a build that
/// never began one is unaffected.
pub(crate) fn settle_owned_shadow<T>(
    vectors: &VectorStore,
    model_id: &str,
    outcome: Result<T, String>,
    completed: impl Fn(&T) -> bool,
) -> Result<T, String> {
    match outcome {
        Ok(report) if completed(&report) => Ok(report),
        Ok(report) => {
            vectors
                .abandon_shadow_generation(&[model_id])
                .map_err(|e| format!("{e:?}"))?;
            Ok(report)
        }
        Err(error) => {
            let _ = vectors.abandon_shadow_generation(&[model_id]);
            Err(error)
        }
    }
}
