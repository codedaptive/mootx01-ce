use std::sync::atomic::AtomicBool;
use std::time::Duration;
use crate::protocol::{WorkerRequest, WorkerResponse};
use crate::ModelComputeUnit;
use super::{HostingPart, MootAIChild, MootAIFailure, MootAIModelChild};

impl MootAIChild {
    pub fn exchange(&self, model: Option<&str>, package_id: Option<&str>, timeout: Duration, answers_work: bool,
                build: &dyn Fn(u64) -> WorkerRequest, cancelled: &AtomicBool)
        -> Result<(WorkerResponse, u64), MootAIFailure> {
        self.exchange_on_unit(model, None, package_id, timeout, answers_work, build, cancelled)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn exchange_on_unit(&self, model: Option<&str>, start_unit: Option<ModelComputeUnit>, package_id: Option<&str>,
                timeout: Duration, answers_work: bool, build: &dyn Fn(u64) -> WorkerRequest, cancelled: &AtomicBool)
        -> Result<(WorkerResponse, u64), MootAIFailure> {
        self.route(model, start_unit, package_id, &build(0))?
            .exchange(model, package_id, timeout, answers_work, build, cancelled)
    }

    fn route(&self, model: Option<&str>, start_unit: Option<ModelComputeUnit>, package_id: Option<&str>,
             request: &WorkerRequest) -> Result<MootAIModelChild, MootAIFailure> {
        if let Some(package) = package_id.map(String::from).or_else(|| package_of(request)) {
            return Ok(self.child_for(&package, None, None));
        }
        if let Some(model) = model { return Ok(self.child_for(model, start_unit, HostingPart::serving(request))); }
        self.every_child().into_iter().find(MootAIModelChild::is_running)
            .ok_or_else(|| MootAIFailure::Unavailable("no mootai child runs".into()))
    }
}

fn package_of(request: &WorkerRequest) -> Option<String> {
    request.classifier_load.as_ref().map(|load| load.descriptor.package_id.clone())
        .or_else(|| request.classify.as_ref().map(|classify| classify.package_id.clone()))
        .or_else(|| request.generate.as_ref().map(|generate| generate.package_id.clone()))
        .or_else(|| request.classifier_unload.as_ref().map(|unload| unload.package_id.clone()))
}
