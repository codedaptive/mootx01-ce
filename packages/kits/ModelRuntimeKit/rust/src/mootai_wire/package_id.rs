use crate::protocol::WorkerRequest;

/// The package a classifier operation names.
pub(super) fn package_id(request: &WorkerRequest) -> Option<&str> {
    request.classifier_load.as_ref().map(|l| l.descriptor.package_id.as_str())
        .or(request.classify.as_ref().map(|c| c.package_id.as_str()))
        .or(request.generate.as_ref().map(|g| g.package_id.as_str()))
        .or(request.classifier_unload.as_ref().map(|u| u.package_id.as_str()))
}
