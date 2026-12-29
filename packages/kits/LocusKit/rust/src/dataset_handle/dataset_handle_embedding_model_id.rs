/// Sentinel `embedding_model_id` for dataset handle drawers.
///
/// Dataset handles carry no vector embedding — there is no content blob to
/// embed. The sentinel satisfies `DrawerStore::add_drawer`'s non-empty
/// validation while making the intent explicit. The SynapseKit encode pipeline
/// skips drawers whose model ID does not match a registered model.
pub const DATASET_HANDLE_EMBEDDING_MODEL_ID: &str = "dataset-handle";
