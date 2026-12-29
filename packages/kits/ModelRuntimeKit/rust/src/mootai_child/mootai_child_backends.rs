use crate::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};
use super::{MootAIBackend, MootAIChild, MootAIFailure, MootAIModelChild};

impl MootAIChild {
    pub fn backend(&self, descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>)
        -> Result<MootAIBackend, MootAIFailure> {
        self.child_for(&descriptor.package_id, None, None).backend(descriptor, judge_template_sha256)
    }

    pub fn load_backend(&self, descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>)
        -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        self.backend(descriptor, judge_template_sha256)
            .map(|backend| Box::new(backend) as Box<dyn ModelRuntimeBackend>)
            .map_err(|failure| failure.runtime_failure())
    }

    pub fn stop_if_unused(&self) -> bool {
        self.every_child().iter().map(MootAIModelChild::stop_if_unused).fold(false, |any, stopped| any || stopped)
    }
}
