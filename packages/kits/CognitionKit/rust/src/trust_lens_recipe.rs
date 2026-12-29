//! TrustLens: provenance-weighted grounding (Lens 6, Grounding & Trust). Recall
//! drawers, rank them by source-type authority (Canonical and User above Derived
//! and the rest, with confidence as tiebreak), and synthesize the trust-ordered
//! set so the most trustworthy memories ground the context first.
//!
//! Sequencing only: GLK recall, the drawer provenance accessors, and NeuronKit
//! `synthesize`. Read-only.
//!
//! Trust signal: `source_type` is used because it is settable at capture and
//! varies. `confirmation` is not used. Ranking ignores confirmation, so a
//! user-confirmed boost is not applied.
//!
//! If a `MatrixCalibrationCurve` is supplied, the ranked confidences are calibrated
//! via `neuron_kit::calibrate` and returned as `calibrated_confidences`. `None`
//! skips calibration. A confidence maps to [0, 1] as `raw_value() / 56`, where 56
//! is the maximum raw value of the 5-point ordinal.

mod run_trust_grounded_synthesis;
mod trust_grounded_output;

pub use run_trust_grounded_synthesis::run_trust_grounded_synthesis;
pub use trust_grounded_output::TrustGroundedOutput;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
