// scenario_profile/partial_eq_for_scenario_profile.rs
//
// `PartialEq` for `ScenarioProfile`.

use super::ScenarioProfile;

/// Custom `PartialEq` that excludes `tournament_report`. Two profiles with the
/// same persisted fields are logically equal regardless of any runtime-only
/// advisory report attached to one of them.
impl PartialEq for ScenarioProfile {
    fn eq(&self, other: &Self) -> bool {
        self.profile_id == other.profile_id
            && self.name == other.name
            && self.framing_parameters == other.framing_parameters
            && self.scoring_breakdown == other.scoring_breakdown
            && self.preference_weights == other.preference_weights
            && self.created_at == other.created_at
            && self.training_eligible == other.training_eligible
        // tournament_report intentionally excluded: runtime-only, not persisted.
    }
}
