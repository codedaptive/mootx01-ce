use model_runtime_kit::{ModelPackageDescriptor,ModelRuntimeBackend,ModelRuntimeBackendFactory,RuntimeFailure};
use super::{registered_backend,InProcessFactory,JUDGE_BACKENDS};
#[cfg(feature="arctic-selector")]
use super::arctic_selector_runtime;

impl ModelRuntimeBackendFactory for InProcessFactory {
    fn load(&self,descriptor:&ModelPackageDescriptor)->Result<Box<dyn ModelRuntimeBackend>,RuntimeFailure> {
        if descriptor.backend_abi==fact_extraction_kit_providers::fact_judge_runtime::BACKEND_ABI {
            descriptor.validate_identity()?;
            return JUDGE_BACKENDS.backend(descriptor);
        }
        if let Some(loaded)=registered_backend::registered_backend(descriptor) { return loaded; }
        #[cfg(feature="arctic-selector")]
        if descriptor.architecture=="arctic-cls-multihead-v1" {
            return arctic_selector_runtime::load_backend(descriptor);
        }
        // A finder's Arctic member: its categories head at the member's temperature.
        #[cfg(feature="arctic-selector")]
        if descriptor.architecture==fact_extraction_kit_providers::arctic_selector::ARCTIC_MEMBER_ARCHITECTURE {
            return arctic_selector_runtime::load_member_backend(descriptor);
        }
        Err(RuntimeFailure::UnsupportedPackage)
    }
}
