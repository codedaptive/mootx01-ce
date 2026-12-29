//! `owned_building_generation`.

use synapsekit::VectorStore;

/// The generation of the building shadow that `model_id` owns, when a stopped
/// build left one open (SPEC B-30). `None` when the model has no unfinished
/// build. The owning build calls this first, before any budget or cohort check,
/// so it resumes the shadow instead of beginning a new one.
pub(crate) fn owned_building_generation(
    vectors: &VectorStore,
    model_id: &str,
) -> Result<Option<i64>, String> {
    let building = vectors
        .building_shadow_generations()
        .map_err(|e| format!("{e:?}"))?;
    Ok(building.get(model_id).copied())
}
