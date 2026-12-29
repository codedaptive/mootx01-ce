// scenario_profile/scenario_profile_impl.rs
//
// Inherent impl of `ScenarioProfile`.

use crate::tournament_live::TournamentReport;
use std::collections::BTreeMap;

use super::ScenarioProfile;

impl ScenarioProfile {
    pub fn new(
        profile_id: String,
        name: String,
        framing_parameters: BTreeMap<String, String>,
        scoring_breakdown: BTreeMap<String, f64>,
        preference_weights: BTreeMap<String, f64>,
        created_at: String,
        training_eligible: bool,
    ) -> Self {
        Self {
            profile_id,
            name,
            framing_parameters,
            scoring_breakdown,
            preference_weights,
            created_at,
            training_eligible,
            tournament_report: None,
        }
    }

    /// Construct a ScenarioProfile with an attached `TournamentReport`.
    /// Callers can attach a live tournament outcome at construction
    /// time. The report is runtime-only and is not persisted.
    #[allow(clippy::too_many_arguments)]
    pub fn with_report(
        profile_id: String,
        name: String,
        framing_parameters: BTreeMap<String, String>,
        scoring_breakdown: BTreeMap<String, f64>,
        preference_weights: BTreeMap<String, f64>,
        created_at: String,
        training_eligible: bool,
        tournament_report: TournamentReport,
    ) -> Self {
        Self {
            profile_id,
            name,
            framing_parameters,
            scoring_breakdown,
            preference_weights,
            created_at,
            training_eligible,
            tournament_report: Some(tournament_report),
        }
    }
}
