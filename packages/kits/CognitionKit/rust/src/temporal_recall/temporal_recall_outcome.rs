//! The temporal-recall outcome.

use neuron_kit::query_date_window::QueryDateWindow;

use super::{TemporalGrab, TemporalMatch, TemporalWindowMode};

/// The recipe's outcome.
#[derive(Debug, Clone)]
pub struct TemporalRecallOutcome {
    pub matches: Vec<TemporalMatch>,
    pub windows: Vec<QueryDateWindow>,
    /// "explicit" | "parsed" | "date-seeking" | "none".
    pub window_source: String,
    pub mode: TemporalWindowMode,
    /// The grab arm that supplied the candidates.
    pub grab: TemporalGrab,
    /// The sliding-window pad (days) at which the member quorum was met;
    /// 0 = the stated window sufficed. Meaningless when `windows` is empty.
    pub applied_pad: i64,
}
