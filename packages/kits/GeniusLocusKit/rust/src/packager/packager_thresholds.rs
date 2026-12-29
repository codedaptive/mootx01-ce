// packager/packager_thresholds.rs — the tunable gate thresholds and their spec
// defaults.

/// Tunable gate thresholds. All fields carry spec-default values.
///
/// In normal operation these are derived from `RecallTuningManifest::packager_thresholds()`.
/// Overriding is primarily for tests and the quality optimizer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PackagerThresholds {
    /// CONFIDENT gate: minimum top-margin (m1). Default: 0.25.
    pub t1: f64,
    /// CONFIDENT gate: minimum lane agreement (m2). Default: 0.50.
    pub t2: f64,
    /// WEAK gate: m1 ceiling below which WEAK fires (t1′). Default: 0.05.
    pub t1_prime: f64,
    /// WEAK gate: span-cosine-spread floor below which WEAK fires (t3'). Default: 0.10.
    pub t3_prime: f64,
    /// Score-cliff ratio threshold (c). Default: 0.20.
    pub c: f64,
    /// Minimum response rows (k_min). Default: 3.
    pub k_min: usize,
    /// Maximum response rows (k_max). Default: 20.
    pub k_max: usize,
}

impl Default for PackagerThresholds {
    fn default() -> Self {
        Self {
            t1: 0.25,
            t2: 0.50,
            t1_prime: 0.05,
            t3_prime: 0.10,
            c: 0.20,
            k_min: 3,
            k_max: 20,
        }
    }
}
