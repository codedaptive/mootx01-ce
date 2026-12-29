use super::{V2DreamCycleReceipt, V2DreamStatus};

/// Typed service result before the selected surface places lifecycle state in
/// envelope metadata or renders a structured refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2DreamResult {
    pub status: V2DreamStatus,
    pub cycle: Option<V2DreamCycleReceipt>,
}
