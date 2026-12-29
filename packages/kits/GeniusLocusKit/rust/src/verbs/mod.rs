// verbs/mod.rs — Rust vocabulary and frame types for the GeniusLocusKit
// verb surface.
//
// The (Verb, Noun) acceptance enumeration and the nine-verb method-name set
// are conformance-tested by `tests/verb_parity.rs`. Changes to verb names,
// frame slot sets, or acceptance rows must keep that test green.
//
// The live verb dispatch surface is `EstateCoordinator` in `coordinator.rs`.
// The taxonomy (VerbError, VERB_NAMES, Verb, Noun, SurfaceTarget) lives in
// `lexicon.rs` and is imported by the coordinator and the parity tests.

pub mod frames;
pub mod lexicon;
pub mod system_state_propose_frame;

pub use frames::{
    AssociateFrame, CaptureFrame, ExpungeFrame, LatticeAnchor, LearnFrame, MutateFrame,
    MutationKind, ProposeFrame, ReanchorFrame, RecallFrame, WithdrawFrame,
};
pub use lexicon::{
    Acceptance, Adjective, Noun, NounRole, SurfaceTarget, Verb, VerbError, VerbFlow, VERB_NAMES,
};
pub use system_state_propose_frame::SystemStateProposeFrame;
