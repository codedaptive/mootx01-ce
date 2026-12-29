use crate::ModelPackageDescriptor;
use super::{ModelHost, ModelHostError, failure_status};

impl ModelHost {
    pub(crate) fn refused_backend_load(&self, descriptor: &ModelPackageDescriptor) {
        let package_id = descriptor.package_id.as_str();
        let mut state = self.state();
        if !state.states.contains_key(package_id) && !state.loading_backends.contains_key(package_id)
            && !state.backends.contains_key(package_id) {
            state.record(package_id, failure_status(package_id, &ModelHostError::Failed("unsupportedPackage".into())));
        }
    }
}
