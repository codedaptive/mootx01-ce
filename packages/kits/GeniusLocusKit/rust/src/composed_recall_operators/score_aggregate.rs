// ScoreAggregate: how a unit's member values become the unit's score.

use serde::{Deserialize, Serialize};

/// How a unit's member values become the unit's score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScoreAggregate {
    /// The greatest member value.
    Max,
    /// The sum of member values, in member order.
    Sum,
    /// The sum divided by the member count (0 for an empty unit).
    Mean,
}
