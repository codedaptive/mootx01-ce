// distillation_scorer/distillation_snr.rs
//
// `DistillationSNR`: a cluster's signal-to-noise ratio and distillation readiness.

/// Signal-to-noise ratio for a feature cluster, indicating distillation readiness.
/// Computed by compute_snr over all extracted features in a cluster.
#[derive(Debug, Clone, PartialEq)]
pub struct DistillationSNR {
    /// Ratio of structural signal to episodic noise. Distillation proceeds when snr >= 2.0.
    pub snr: f32,
    /// Total structural weight from structural-threshold-passing features: Σ df(f) for f in V_thresh.
    pub structural_signal: f32,
    /// Total noise energy from sub-threshold features: Σ df(f) for f not in V_thresh.
    pub episodic_noise: f32,
    /// True when snr >= 2.0 — the cluster is coherent enough to distill into a factoid.
    pub ready_to_distill: bool,
}
