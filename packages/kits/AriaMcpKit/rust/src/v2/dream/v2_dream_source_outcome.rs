use super::V2DreamCycleReceipt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2DreamSourceOutcome {
    Completed(V2DreamCycleReceipt),
    Active,
    AlreadyRunning,
    Queued,
}
