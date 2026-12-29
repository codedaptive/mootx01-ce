// maintenance_cycle/propose_frame_out.rs
//
// The `ProposeFrameOut` struct.

/// A proposal the sink receives. The estate sink maps a drawer-target one to
/// GLK's Brain-layer `ProposeFrame`; `kind` is the proposal-kind tag.
#[derive(Clone, Debug, PartialEq)]
pub struct ProposeFrameOut {
    pub target: String,
    pub kind: String,
    pub justification: String,
}
