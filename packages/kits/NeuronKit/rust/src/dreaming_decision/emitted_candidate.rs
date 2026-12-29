// dreaming_decision/emitted_candidate.rs
//
// The `EmittedCandidate` struct.

/// A candidate the gate cleared. ALPHA sends its pair to the dream sink;
/// THETA emits a proposal frame through the sink seam.
#[derive(Clone, Debug, PartialEq)]
pub struct EmittedCandidate {
    pub key: String,
    pub endpoint_a: String,
    pub endpoint_b: String,
    pub attempts: i64,
    pub confidence: f32,
}
