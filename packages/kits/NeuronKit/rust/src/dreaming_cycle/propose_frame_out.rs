// dreaming_cycle/propose_frame_out.rs
//
// The `ProposeFrameOut` struct.

/// A proposal the sink receives. This is the seam's own value type: the
/// production sink (`EstateDreamingSink::propose`) converts it into the GLK
/// `ProposeFrame` and calls `EstateCoordinator::propose`, so the propose verb
/// is live on the estate. `kind` is the proposal-kind tag ("miningPattern").
#[derive(Clone, Debug, PartialEq)]
pub struct ProposeFrameOut {
    pub target: String,
    pub kind: String,
    pub justification: String,
}
