use model_runtime_kit::{
    ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory, RuntimeFailure,
};

use crate::lattice_model_load::LatticeModelLoad;
use crate::onnx_lattice_classifier_architecture::ONNX_LATTICE_CLASSIFIER_ARCHITECTURE;

#[derive(Clone)]
pub struct LatticeClassifierFactory {
    load: LatticeModelLoad,
}

impl LatticeClassifierFactory {
    pub fn onnx(load: LatticeModelLoad) -> Self {
        Self { load }
    }
}

impl std::fmt::Debug for LatticeClassifierFactory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LatticeClassifierFactory").finish_non_exhaustive()
    }
}

impl ModelRuntimeBackendFactory for LatticeClassifierFactory {
    fn load(
        &self,
        descriptor: &ModelPackageDescriptor,
    ) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        if descriptor.architecture != ONNX_LATTICE_CLASSIFIER_ARCHITECTURE
            || !descriptor.supported_task_kinds.contains("classification")
        {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        descriptor.validate_assets()?;
        (self.load)(descriptor)
    }
}
