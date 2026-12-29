use crate::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};
use super::{runtime_failure_for_host_error, BackendLoader, BackendRegistration};
use super::select_backend_loader::select_backend_loader;

pub fn load_registered_backend(registrations: &[BackendRegistration], catch_all: Option<&BackendLoader>,
    descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>)
    -> Option<Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>> {
    if let Err(failure) = descriptor.validate_identity() { return Some(Err(failure)); }
    select_backend_loader(registrations, catch_all, descriptor).map(|selected| selected.and_then(|load|
        load(descriptor, judge_template_sha256).map(|(backend, _)| backend)
            .map_err(|error| runtime_failure_for_host_error(&error))))
}
