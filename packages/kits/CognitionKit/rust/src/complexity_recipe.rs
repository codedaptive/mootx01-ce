//! Complexity — Shannon entropy recipe (Lens 4, Topics).
//!
//! Recall a frame via `EstateCoordinator`, project `field_a` (and
//! optionally `field_b`) values into frequency counts, and compute
//! Shannon entropy (plus optional mutual information) by delegating to
//! `neuron_kit::complexity`. Read-only (B-6, I-6).
//!
//! Supported field names: "room", "wing", "addedBy", "embeddingModelID". Both
//! "room" and "wing" resolve to `parent_node_id` (display names are resolved
//! from the node tree by the caller). Unknown fields are mapped to "_unknown"
//! (B-8 total-over-edge-input posture).

mod complexity_output;
mod run_complexity;

pub use complexity_output::ComplexityOutput;
pub use neuron_kit::{complexity, ComplexityResult};
pub use run_complexity::run_complexity;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
