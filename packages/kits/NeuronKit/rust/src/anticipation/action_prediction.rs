// anticipation/action_prediction.rs
//
// The `ActionPrediction` struct.

/// One predicted action for a target outcome: its Wilson-lower-bound success
/// rate (the ranking key) and the total observations behind it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActionPrediction {
    pub action: u8,
    pub success_rate: f32, // Wilson lower bound, ranked descending
    pub count: u32,
}
