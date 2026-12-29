// bias/preference_strength.rs
//
// The `PreferenceStrength` struct.

/// One room's learned preference strength on the Bradley-Terry log scale,
/// re-centred so the neutral baseline reads 0.
#[derive(Clone, Debug, PartialEq)]
pub struct PreferenceStrength {
    pub label: String,
    pub strength: f64,
    pub confidence_low: f64,
    pub confidence_high: f64,
    pub endorsements: i64,
    pub dismissals: i64,
}
