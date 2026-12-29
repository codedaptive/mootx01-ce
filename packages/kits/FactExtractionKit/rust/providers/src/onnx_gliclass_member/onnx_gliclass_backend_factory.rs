use super::load_onnx_gliclass_member;
use crate::gliclass_member::MEMBER_MANIFEST;
use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory, RuntimeFailure};
use std::path::Path;

pub struct OnnxGliclassBackendFactory;

impl ModelRuntimeBackendFactory for OnnxGliclassBackendFactory {
    fn load(&self, descriptor: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        if descriptor.architecture != "gliclass-onnx" || !descriptor.supported_task_kinds.contains("classification") {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        descriptor.validate_assets()?;
        let manifest =
            descriptor.assets.iter().find(|asset| asset.name == MEMBER_MANIFEST).ok_or(RuntimeFailure::UnsupportedPackage)?;
        let directory = Path::new(&manifest.path).parent().ok_or(RuntimeFailure::AssetMismatch)?;
        Ok(Box::new(load_onnx_gliclass_member(directory)?))
    }
}
