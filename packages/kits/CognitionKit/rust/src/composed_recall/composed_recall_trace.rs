//! The composed recall's per-stage counts.

use serde::{Deserialize, Serialize};

// MARK: - Result

/// How many ids or units each stage held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedRecallTrace {
    /// Ids the gather slot produced.
    pub gathered: usize,
    /// Rows the filter admitted (`bound_rows`).
    pub bounded: usize,
    /// Units the split produced.
    pub units: usize,
    /// Units left after the threshold ops.
    pub after_threshold: usize,
    /// Units the pick returned.
    pub picked: usize,
}
