// anticipation/action_observation.rs
//
// The `ActionObservation` struct.

/// One observed action→outcome event. `success` records whether the action
/// achieved its intended result on that occasion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionObservation {
    pub action: u8,
    pub outcome: u8,
    pub success: bool,
}
