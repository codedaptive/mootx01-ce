//! `SelectorRuntime`: the manager calls a managed selector's `find` makes.
use model_runtime_kit::{
    ClassificationRequest, ModelPackageDescriptor, RuntimeClassification, RuntimeFailure, RuntimeReservation,
    RuntimeReserveRequest, RuntimeSession,
};

/// The manager calls `find` makes, so a test can count them.
pub(super) trait SelectorRuntime {
    fn register(&self, descriptor: ModelPackageDescriptor) -> Result<(), RuntimeFailure>;
    fn reserve(&self, request: RuntimeReserveRequest) -> Result<RuntimeReservation, RuntimeFailure>;
    fn session(&self, package_id: &str, reservation: &RuntimeReservation) -> Result<RuntimeSession, RuntimeFailure>;
    fn classify(&self, session: &RuntimeSession, request: &ClassificationRequest)
        -> Result<RuntimeClassification, RuntimeFailure>;
    fn release(&self, reservation: &RuntimeReservation);
}
