// bias/preference_baseline.rs
//
// The `PREFERENCE_BASELINE` constant.

/// The reserved name for the shared neutral baseline competitor in the anchor
/// reduction. A curation record literally named this collides with the
/// synthetic baseline and surfaces as `TournamentError::SelfPairing`.
pub const PREFERENCE_BASELINE: &str = "PREFERENCE_BASELINE";
