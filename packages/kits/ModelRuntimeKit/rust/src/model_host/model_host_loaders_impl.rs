use crate::ModelPackageDescriptor;
use crate::protocol::WorkerRequest;
use super::{BackendLoader, BackendRegistration, ModelHostLoaders, MootAIOperation};
use super::select_backend_loader::select_backend_loader;

impl ModelHostLoaders {
    /// Add `registration` to the backend registrations.
    pub fn register_backend(&mut self, registration: BackendRegistration) {
        self.backend_registrations.push(registration);
    }

    /// Add `operation` to the envelope operations.
    pub fn register_operation(&mut self, operation: MootAIOperation) {
        self.operations.push(operation);
    }

    /// The loader of `descriptor`'s package: the one registration that matches
    /// it, else the catch-all `backends`. Two or more matches give `None`, so
    /// no model is served by two loaders (MODELRUNTIMEKIT_SPEC § The model
    /// worker program). Swift twin: `backendLoader(for:)`.
    pub fn backend_loader_for(&self, descriptor: &ModelPackageDescriptor) -> Option<&BackendLoader> {
        select_backend_loader(&self.backend_registrations, self.backends.as_ref(), descriptor).and_then(Result::ok)
    }

    /// The first registered operation that serves `request`. Swift twin:
    /// `operation(for:)`.
    pub fn operation_for(&self, request: &WorkerRequest) -> Option<&MootAIOperation> {
        self.operations.iter().find(|operation| (operation.serves)(request))
    }
}
