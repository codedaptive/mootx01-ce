// RankContext: everything the Ranker needs beyond the rows.

use std::collections::HashMap;

use crate::recall::GLKRecallScoring;
use crate::recall_signal_budget::RecallSignalBudget;

use super::RecallFormula;

/// Everything the Ranker needs beyond the rows.
pub struct RankContext<'a> {
    pub formula: RecallFormula,
    pub parameters: HashMap<String, f32>,
    pub scoring: GLKRecallScoring,
    pub query: String,
    /// The resolved per-column budget (`Weighted` only); `None` resolves
    /// `RecallWeights::UNIFORM` with no exclusions.
    pub budget: Option<RecallSignalBudget>,
    /// The Shape lane-weight resolver (`Weighted` and `Rrf`).
    pub lane_weight: &'a dyn Fn(&str) -> f32,
    pub dense_discrimination_factor: f32,
    /// Per-slot pinned flag (`Weighted`: the pinned bonus).
    pub pinned: Vec<bool>,
    /// Per-slot tournament rating (`Weighted`: the rating term).
    pub rating: Vec<f32>,
    /// The lane keys the `Rrf` formula fuses, in weight-application order.
    pub rrf_lanes: Vec<String>,
    /// The recall signal log path (developer builds; recall_signal_log.rs),
    /// `None` when no log is configured and always `None` in a shipping
    /// build, where nothing can configure one.
    pub log_path: Option<String>,
    /// The run id the log's query header carries (developer builds), or
    /// `None`.
    pub log_run_id: Option<String>,
    /// Each voting dense provider's normalised cosine per id, for the log
    /// (filled in developer builds only).
    pub dense_signals: &'a HashMap<String, HashMap<String, f32>>,
}
