//! Verb input frames for the estate surface: the capture, tunnel capture,
//! mutation, learn, propose and associate slots.
//!
//! `RecallFrame`, `HydrationLevel`, `Ordering`, and `StateCluster` live in
//! `filter.rs`, so they are not defined here. Callers import from both modules as needed.
//!
//! Per `GENIUSLOCUS_ARCHITECTURE_SPEC_v0.35.md` §§ 7.1 / 7.8.3.

mod associate_frame;
mod associate_frame_new;
mod capture_frame;
mod capture_frame_new;
mod learn_frame;
mod learn_frame_new;
mod mutation_kind;
mod propose_frame;
mod propose_frame_new;
mod tunnel_capture_frame;
mod tunnel_capture_frame_new;
#[cfg(test)]
mod tests;

pub use self::associate_frame::AssociateFrame;
pub use self::capture_frame::CaptureFrame;
pub use self::learn_frame::LearnFrame;
pub use self::mutation_kind::MutationKind;
pub use self::propose_frame::ProposeFrame;
pub use self::tunnel_capture_frame::TunnelCaptureFrame;
