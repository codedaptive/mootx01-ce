use crate::protocol::{WorkerRequest, WorkerResponse};
use super::{ModelComputeUnit, ModelHost};

/// An envelope operation another kit serves on the mootai wire (the fact
/// chain's extraction), registered on `ModelHostLoaders`. Swift twin:
/// `MootAIOperation`.
pub struct MootAIOperation {
    /// The operation's name, e.g. `extraction`.
    pub name: String,
    /// Whether this operation answers `request`.
    pub serves: Box<dyn Fn(&WorkerRequest) -> bool + Send + Sync>,
    /// The chip `request` runs on; `None` while its model is waiting or off.
    pub unit: Box<dyn Fn(&WorkerRequest, &ModelHost) -> Option<ModelComputeUnit> + Send + Sync>,
    /// The answer to `request`.
    pub answer: Box<dyn Fn(&WorkerRequest, &ModelHost) -> WorkerResponse + Send + Sync>,
}
