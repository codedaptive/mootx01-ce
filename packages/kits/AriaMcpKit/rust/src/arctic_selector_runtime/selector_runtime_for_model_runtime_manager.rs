//! `SelectorRuntime` for the shared `ModelRuntimeManager`: each call forwards to the manager.
use super::SelectorRuntime;
use model_runtime_kit::{
    ClassificationRequest, ModelPackageDescriptor, ModelRuntimeManager, RuntimeClassification, RuntimeFailure,
    RuntimeReservation, RuntimeReserveRequest, RuntimeSession,
};

impl SelectorRuntime for ModelRuntimeManager {
    fn register(&self, descriptor: ModelPackageDescriptor) -> Result<(), RuntimeFailure> {
        ModelRuntimeManager::register(self, descriptor)
    }
    fn reserve(&self, request: RuntimeReserveRequest) -> Result<RuntimeReservation, RuntimeFailure> {
        ModelRuntimeManager::reserve(self, request)
    }
    fn session(&self, package_id: &str, reservation: &RuntimeReservation) -> Result<RuntimeSession, RuntimeFailure> {
        ModelRuntimeManager::session(self, package_id, reservation)
    }
    fn classify(&self, session: &RuntimeSession, request: &ClassificationRequest)
        -> Result<RuntimeClassification, RuntimeFailure> {
        ModelRuntimeManager::classify(self, session, request)
    }
    fn release(&self, reservation: &RuntimeReservation) {
        ModelRuntimeManager::release(self, reservation)
    }
}
