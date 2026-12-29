//! `CancellationStage`: how far a cancelled job got.

use serde_json::{json, Value};

use super::transfer_counts::TransferCounts;

/// Discriminated by `stage` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CancellationStage {
    /// Cancelled before any write: nothing committed.
    BeforeCommit,
    /// Cancelled mid-write: `counts` is what committed.
    DuringCommit { counts: TransferCounts },
    /// Cancelled after the writes finished.
    AfterCommit { counts: TransferCounts },
}

impl CancellationStage {
    pub fn to_json(&self) -> Value {
        match self {
            Self::BeforeCommit => json!({"stage": "beforeCommit"}),
            Self::DuringCommit { counts } => json!({"stage": "duringCommit", "counts": counts.to_json()}),
            Self::AfterCommit { counts } => json!({"stage": "afterCommit", "counts": counts.to_json()}),
        }
    }
}

#[cfg(test)] #[path = "cancellation_stage_tests.rs"] mod tests;
