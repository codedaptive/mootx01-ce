//! `FormalConcept`: one maximal `(extent, intent)` pair.

use super::{FormalAttribute, RowId};

/// One formal concept: a maximal `(extent, intent)` pair where every
/// row in `extent` carries every attribute in `intent`. Both sides
/// are materialized as sorted vectors at the boundary so output
/// order is deterministic and language-agnostic.
#[derive(Debug, Clone, PartialEq)]
pub struct FormalConcept {
    /// Rows carrying every attribute in `intent`, ascending.
    pub extent: Vec<RowId>,
    /// Attributes common to every row in `extent`, ascending.
    pub intent: Vec<FormalAttribute>,
    /// `extent.len()`, the standard FCA support measure.
    pub support: usize,
    /// Sampled Kuznetsov stability estimate. `None` when the miner
    /// runs with `stability_budget == 0` (the default). Populated by `StabilityEstimator::estimate`
    /// when `stability_budget > 0`. Never exact subset enumeration.
    pub stability: Option<f64>,
}
