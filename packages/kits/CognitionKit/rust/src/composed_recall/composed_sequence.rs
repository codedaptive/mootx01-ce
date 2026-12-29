//! The composed recall's sequence slot.

use genius_locus_kit::composed_recall_operators::{SequenceKey, SplitRule, UnitOrder};
use serde::{Deserialize, Serialize};

/// The sequence slot: what rows are ordered by, where they split into units,
/// and the order units are read in.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ComposedSequence {
    /// The row order (`order`), always oldest first so `split` reads rows in
    /// time.
    pub key: SequenceKey,
    /// Where rows split into units (`split`).
    pub split: SplitRule,
    /// The unit time units are ordered by (`order_units`).
    #[serde(rename = "unitOrder")]
    pub unit_order: UnitOrder,
    /// Units newest first (the order `pick` expects) when true.
    #[serde(rename = "newestFirst")]
    pub newest_first: bool,
}
