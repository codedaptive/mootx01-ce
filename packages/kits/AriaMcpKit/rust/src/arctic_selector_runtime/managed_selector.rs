//! `ManagedSelector`: the standalone Arctic selector, scored in the shared manager.
use super::SelectorPolicy;
use model_runtime_kit::{ModelPackageDescriptor, RuntimeLabel};

pub(super) struct ManagedSelector {
    pub(super) policy: Box<dyn SelectorPolicy>,
    pub(super) descriptor: ModelPackageDescriptor,
    pub(super) owner_id: String,
    pub(super) labels: Vec<RuntimeLabel>,
}
