// bradley_terry/preference_observation.rs
//
// `PreferenceObservation`: One preference observation from a RecallTrace.

use substrate_types::RowId;

/// One preference observation from a RecallTrace. The `winner`
/// was selected by the user/agent; the `losers` were surfaced in
/// the same candidate set but ignored.
#[derive(Debug, Clone)]
pub struct PreferenceObservation {
    pub winner_id: RowId,
    pub losers: Vec<RowId>,
    pub weight: f64,         // typically 1.0 per RecallTrace
}
