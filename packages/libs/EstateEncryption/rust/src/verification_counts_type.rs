//! The four row counts that gate the swap.

/// The four row counts that gate the swap: what a user cannot regenerate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerificationCounts {
    pub drawers: i64,
    pub kg_facts: i64,
    pub tunnels: i64,
    pub recall_traces: i64,
}

mod display;
