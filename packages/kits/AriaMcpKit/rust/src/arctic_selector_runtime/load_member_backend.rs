use super::Backend;
use fact_extraction_kit_providers::OnnxArcticMember;
use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};
use std::path::Path;

pub(in crate::process_model_runtime) fn load_member_backend(
    descriptor: &ModelPackageDescriptor,
) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
    descriptor.validate_assets()?;
    let manifest = descriptor
        .assets
        .iter()
        .find(|a| a.name == "member_manifest.json")
        .ok_or(RuntimeFailure::AssetMismatch)?;
    let directory = Path::new(&manifest.path).parent().ok_or(RuntimeFailure::AssetMismatch)?;
    Ok(Box::new(Backend::Onnx(OnnxArcticMember::load(directory)?)))
}
