//! The composed recall's wire configuration.

use serde::{Deserialize, Serialize};

use super::{ComposedSelect, ComposedSequence, GatherCombine, GatherSource};

/// The wire configuration of one composed recall: every key is required (a
/// missing key fails to decode; an unknown operator name fails to decode).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComposedRecallConfig {
    /// The user's words, verbatim: the score reads' query and every search
    /// source's default text.
    pub query: String,
    /// The gather sources, at least one.
    pub gather: Vec<GatherSource>,
    /// How the sources' sets combine.
    pub combine: GatherCombine,
    /// The sequence slot.
    pub sequence: ComposedSequence,
    /// The select slot.
    pub select: ComposedSelect,
    /// Units returned (the pick's limit), at least 1.
    pub limit: i64,
    /// Per-unit body budget in Unicode scalars, at least 1.
    #[serde(rename = "unitBudgetChars")]
    pub unit_budget_chars: i64,
}
