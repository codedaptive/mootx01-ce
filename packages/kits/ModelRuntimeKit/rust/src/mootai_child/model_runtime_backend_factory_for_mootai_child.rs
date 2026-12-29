use crate::{ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory, RuntimeFailure};
use super::MootAIChild;

impl ModelRuntimeBackendFactory for MootAIChild {
    /// A package loaded in the child (`backend`, no judge digest).
    fn load(&self, descriptor: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        self.load_backend(descriptor, None)
    }
}
