//! `RecallTuningManifest`: The optimizer-tunable recall knobs stored under the estate manifest key
//! `"recall_tuning"`.

/// The optimizer-tunable recall knobs stored under the estate manifest key
/// `"recall_tuning"`.
///
/// Absent or malformed JSON falls back to `RecallTuningManifest::default()` (the
/// spec constants) — the fail-quiet contract the recall path applies. Partial JSON
/// fills absent keys with spec defaults via `#[serde(default = …)]` annotations.
///
/// The seven packager threshold fields are also fail-quiet: absent keys fill
/// with spec defaults. They are read by `packager_thresholds()`.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
pub struct RecallTuningManifest {
    /// RRF reciprocal rank fusion constant k. Default: 60. Spec § 4.1.
    #[serde(default = "RecallTuningManifest::default_rrf_k", rename = "rrf_k")]
    pub rrf_k: u32,
    /// MMR diversity re-rank lambda (0–1; 0 = pure diversity, 1 = pure relevance).
    /// Default: 0.7. Spec § 4.1.
    #[serde(default = "RecallTuningManifest::default_mmr_lambda", rename = "mmr_lambda")]
    pub mmr_lambda: f32,
    /// BM25 weight in the RRF blend. Default: 0.3. Spec § 4.1.
    #[serde(default = "RecallTuningManifest::default_rrf_bm25_weight", rename = "rrf_bm25_weight")]
    pub rrf_bm25_weight: f32,
    /// Vector (embedding) weight in the RRF blend. Default: 0.7. Spec § 4.1.
    #[serde(default = "RecallTuningManifest::default_rrf_vector_weight", rename = "rrf_vector_weight")]
    pub rrf_vector_weight: f32,

    // MARK: Packager thresholds (GLKResultsPackager)

    /// CONFIDENT gate: minimum top-margin (m1). Spec default: 0.25.
    #[serde(default = "RecallTuningManifest::default_packager_t1", rename = "packager_t1")]
    pub packager_t1: f64,
    /// CONFIDENT gate: minimum lane agreement (m2). Spec default: 0.50.
    #[serde(default = "RecallTuningManifest::default_packager_t2", rename = "packager_t2")]
    pub packager_t2: f64,
    /// WEAK gate: m1 ceiling below which WEAK fires (t1'). Spec default: 0.05.
    #[serde(default = "RecallTuningManifest::default_packager_t1_prime", rename = "packager_t1_prime")]
    pub packager_t1_prime: f64,
    /// WEAK gate: dense-spread floor (t3'). Spec default: 0.10.
    #[serde(default = "RecallTuningManifest::default_packager_t3_prime", rename = "packager_t3_prime")]
    pub packager_t3_prime: f64,
    /// Score-cliff ratio threshold (c). Spec default: 0.20.
    #[serde(default = "RecallTuningManifest::default_packager_c", rename = "packager_c")]
    pub packager_c: f64,
    /// Minimum response rows (k_min). Spec default: 3.
    #[serde(default = "RecallTuningManifest::default_packager_k_min", rename = "packager_k_min")]
    pub packager_k_min: usize,
    /// Maximum response rows (k_max). Spec default: 20.
    #[serde(default = "RecallTuningManifest::default_packager_k_max", rename = "packager_k_max")]
    pub packager_k_max: usize,
}

impl Default for RecallTuningManifest {
    fn default() -> Self {
        Self {
            rrf_k: Self::default_rrf_k(),
            mmr_lambda: Self::default_mmr_lambda(),
            rrf_bm25_weight: Self::default_rrf_bm25_weight(),
            rrf_vector_weight: Self::default_rrf_vector_weight(),
            packager_t1: Self::default_packager_t1(),
            packager_t2: Self::default_packager_t2(),
            packager_t1_prime: Self::default_packager_t1_prime(),
            packager_t3_prime: Self::default_packager_t3_prime(),
            packager_c: Self::default_packager_c(),
            packager_k_min: Self::default_packager_k_min(),
            packager_k_max: Self::default_packager_k_max(),
        }
    }
}

impl RecallTuningManifest {
    fn default_rrf_k() -> u32 { 60 }
    fn default_mmr_lambda() -> f32 { 0.7 }
    fn default_rrf_bm25_weight() -> f32 { 0.3 }
    fn default_rrf_vector_weight() -> f32 { 0.7 }
    // Packager threshold defaults (spec constants).
    fn default_packager_t1() -> f64 { 0.25 }
    fn default_packager_t2() -> f64 { 0.50 }
    fn default_packager_t1_prime() -> f64 { 0.05 }
    fn default_packager_t3_prime() -> f64 { 0.10 }
    fn default_packager_c() -> f64 { 0.20 }
    fn default_packager_k_min() -> usize { 3 }
    fn default_packager_k_max() -> usize { 20 }

    /// Extract the packager thresholds as a `PackagerThresholds` value for direct
    /// use by the packager (`crate::packager`).
    pub fn packager_thresholds(&self) -> crate::packager::PackagerThresholds {
        crate::packager::PackagerThresholds {
            t1: self.packager_t1,
            t2: self.packager_t2,
            t1_prime: self.packager_t1_prime,
            t3_prime: self.packager_t3_prime,
            c: self.packager_c,
            k_min: self.packager_k_min,
            k_max: self.packager_k_max,
        }
    }
}
