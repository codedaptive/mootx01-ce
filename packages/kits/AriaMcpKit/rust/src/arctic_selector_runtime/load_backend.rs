use super::{selected_library_digest, Backend};
use fact_extraction_kit_providers::OnnxArcticSelector;
use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};
use std::path::Path;

pub(in crate::process_model_runtime) fn load_backend(
    descriptor: &ModelPackageDescriptor,
) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
    let manifest = descriptor
        .assets
        .iter()
        .find(|a| a.name == "selector_manifest.json")
        .ok_or(RuntimeFailure::AssetMismatch)?;
    let directory = Path::new(&manifest.path)
        .parent()
        .ok_or(RuntimeFailure::AssetMismatch)?;
    let digest = selected_library_digest(&descriptor.adapter_version)?;
    Ok(Box::new(Backend::Selector(
        OnnxArcticSelector::load(directory, digest)?,
    )))
}
