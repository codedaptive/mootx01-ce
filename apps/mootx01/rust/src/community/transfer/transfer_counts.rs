//! `TransferCounts`: what a transfer did with its records.

use serde_json::{json, Value};

/// The records a job transferred, skipped, found in conflict, excluded by
/// policy and failed on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransferCounts {
    pub transferred: usize,
    pub skipped: usize,
    pub conflicted: usize,
    pub excluded: usize,
    pub failed: usize,
}

impl TransferCounts {
    pub fn to_json(&self) -> Value {
        json!({
            "transferred": self.transferred,
            "skipped": self.skipped,
            "conflicted": self.conflicted,
            "excluded": self.excluded,
            "failed": self.failed,
        })
    }
}

#[cfg(test)] #[path = "transfer_counts_tests.rs"] mod tests;
