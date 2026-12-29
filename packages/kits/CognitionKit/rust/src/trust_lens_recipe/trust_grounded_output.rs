use neuron_kit::{CalibratedValue, ContextDocument};

/// Provenance-weighted grounding output: the synthesized context, the drawer
/// ids in trust order (most authoritative first), and how many are high-trust.
#[derive(Debug, Clone, PartialEq)]
pub struct TrustGroundedOutput {
    pub context: ContextDocument,
    /// Recalled drawer ids, most-trusted first.
    pub ranked_ids: Vec<String>,
    /// Count of high-trust rows (Canonical or User source type).
    pub high_trust_count: usize,
    /// Calibrated confidences in ranked order, one per recalled drawer. Present only
    /// when a `MatrixCalibrationCurve` was supplied.
    pub calibrated_confidences: Option<Vec<CalibratedValue>>,
}
