//! [`GATE_LIVENESS_REPORTER`]: where the process-wide gate-liveness reporter is kept.

use std::sync::OnceLock;

use serving_lib::GateLivenessFailure;

/// The reporter installed by [`super::install_gate_liveness_reporter`], if any.
pub(super) static GATE_LIVENESS_REPORTER: OnceLock<fn(GateLivenessFailure)> = OnceLock::new();
