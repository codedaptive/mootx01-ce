// bradley_terry/preference_observation_impl.rs
//
// Inherent impl of `PreferenceObservation`.

use substrate_types::RowId;

use super::PreferenceObservation;

impl PreferenceObservation {
    pub fn new(winner_id: RowId, losers: Vec<RowId>) -> Self {
        Self { winner_id, losers, weight: 1.0 }
    }

    pub fn with_weight(winner_id: RowId, losers: Vec<RowId>, weight: f64) -> Self {
        Self { winner_id, losers, weight }
    }
}
