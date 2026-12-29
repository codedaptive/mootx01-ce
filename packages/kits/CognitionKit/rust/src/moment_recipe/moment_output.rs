use neuron_kit::MomentSignatureResult;

/// Moment recipe output: the OR-reduced window signature and ranked comparison
/// candidates, plus the observation counts.
#[derive(Debug, Clone, PartialEq)]
pub struct MomentOutput {
    pub result: MomentSignatureResult,
    /// Count of fingerprints in the primary window.
    pub window_count: usize,
    /// Count of fingerprints in each comparison window, in input order.
    /// Comparison windows whose fingerprint count was zero contributed
    /// no candidate.
    pub comparison_counts: Vec<usize>,
}
