use crate::{ChipSlotCount, ModelLoadStatus};

/// What a mootai child reported about itself (`MootAIChild::health`). Swift
/// twin: `MootAIHealth`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MootAIHealth {
    /// Free slots per chip.
    pub slots: Option<ChipSlotCount>,
    /// Every model's load state.
    pub load_states: Vec<ModelLoadStatus>,
    /// The child's resident memory; `None` where the kernel does not report
    /// it, and also when the sample cannot be taken without waiting (another
    /// thread holds the child's state or the child itself).
    pub resident_bytes: Option<i64>,
}
