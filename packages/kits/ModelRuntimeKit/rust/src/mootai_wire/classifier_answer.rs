use crate::classifier_worker::run_on_backend;
use crate::model_host::runtime_failure_for_host_error;
use crate::protocol::{WorkerRequest, WorkerResponse};
use crate::{ModelHost, RuntimeFailure};
use super::code::code;
use super::package_id::package_id;

pub(super) fn classifier_answer(request: &WorkerRequest, host: &ModelHost) -> WorkerResponse {
    let id = request.request_id;
    let Some(package_id) = package_id(request).map(String::from) else {
        return WorkerResponse::failure(id, "classifier worker request must select exactly one operation");
    };
    if let Some(load) = &request.classifier_load {
        if load.descriptor.validate_identity().is_err() {
            host.refused_backend_load(&load.descriptor);
            return WorkerResponse::runtime_failure(id, &RuntimeFailure::UnsupportedPackage);
        }
        return match host.load_backend(&load.descriptor, load.judge_template_sha256.as_deref()) {
            Ok(()) => WorkerResponse::acknowledgement(id, package_id),
            Err(error) => WorkerResponse { error_code: code(&package_id, host),
                ..WorkerResponse::runtime_failure(id, &runtime_failure_for_host_error(&error)) },
        };
    }
    if request.classifier_unload.is_some() {
        host.unload_backend(&package_id);
        return WorkerResponse::acknowledgement(id, package_id);
    }
    host.with_backend(&package_id, |backend| run_on_backend(request, backend))
        .unwrap_or_else(|| WorkerResponse::runtime_failure(id, &RuntimeFailure::UnsupportedPackage))
}
