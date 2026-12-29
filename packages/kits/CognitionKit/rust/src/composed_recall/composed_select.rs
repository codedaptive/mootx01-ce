//! The composed recall's select slot.

use genius_locus_kit::composed_recall_operators::{PickMode, ScoreAggregate, ScoreSignal, UnitThreshold};
use serde::{Deserialize, Serialize};

/// The select slot: the score columns read, how member values aggregate per
/// unit, the threshold ops, whether explicit revisions apply, and the pick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComposedSelect {
    /// The signals scored, one column each, in this order. Each at most once.
    pub score: Vec<ScoreSignal>,
    /// How a unit's member values become its score.
    pub aggregate: ScoreAggregate,
    /// Membership filters, applied in order; each reads a column `score`
    /// requests.
    pub thresholds: Vec<UnitThreshold>,
    /// Run `apply_revisions` before the pick.
    pub revisions: bool,
    /// Which units the pick keeps: the latest, every unit, or the latest with the unit it replaced.
    pub pick: PickMode,
}
