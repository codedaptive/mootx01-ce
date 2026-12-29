use crate::protocol::{WorkerRequest, PROTOCOL_VERSION};
use crate::{ModelComputeUnit, ModelHost};
use super::package_id::package_id;

pub fn unit_for(request: &WorkerRequest, host: &ModelHost) -> Option<ModelComputeUnit> {
    if request.protocol_version != PROTOCOL_VERSION || request.operation_count() != 1 || request.health.is_some()
        || request.classifier_unload.is_some()
        || request.classifier_load.as_ref().is_some_and(|load| load.descriptor.validate_identity().is_err()) {
        return None;
    }
    if let Some(model) = request.encode.as_ref().map(|e| &e.model).or(request.score.as_ref().map(|s| &s.model)) {
        return host.unit_for(model, ModelComputeUnit::NeuralEngine);
    }
    if let Some(package_id) = package_id(request) {
        return host.unit_for(package_id, ModelComputeUnit::NeuralEngine);
    }
    host.loaders().operation_for(request).and_then(|operation| (operation.unit)(request, host))
}
