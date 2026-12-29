// ComposedUnit: consecutive rows the split rule kept together, with their score columns.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::ComposedRow;

/// A unit: consecutive rows the split rule kept together, with one score
/// column per signal read and the index of the unit that explicitly revises
/// it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedUnit {
    /// The unit's rows, in sequence order.
    pub members: Vec<ComposedRow>,
    /// The earliest member event time.
    pub first_time: i64,
    /// The latest member event time.
    pub last_time: i64,
    /// Signal name (`ScoreSignal::name`) to the unit's aggregated score. One
    /// column per signal read; columns are never fused.
    pub scores: BTreeMap<String, f64>,
    /// Index, in the unit list `apply_revisions` was given, of the unit that
    /// explicitly revises this one; `None` when nothing does.
    pub replaced_by: Option<usize>,
}

impl ComposedUnit {
    /// An unscored, unrevised unit over `members`: `first_time` and
    /// `last_time` are the least and greatest member event times (0 for an
    /// empty unit), so a chain-ordered unit whose times are not monotonic
    /// still reports its true span.
    pub fn new(members: Vec<ComposedRow>) -> Self {
        let first_time = members.iter().map(|m| m.event_time).min().unwrap_or(0);
        let last_time = members.iter().map(|m| m.event_time).max().unwrap_or(0);
        ComposedUnit { members, first_time, last_time, scores: BTreeMap::new(), replaced_by: None }
    }
}
