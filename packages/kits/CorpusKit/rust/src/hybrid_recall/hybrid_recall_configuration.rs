// hybrid_recall_configuration.rs: `HybridRecallConfiguration`, the lane weights, RRF constant and MMR lambda.

#[derive(Debug, Clone, Copy)]
pub struct HybridRecallConfiguration {
    pub vector_weight: f64,
    pub keyword_weight: f64,
    /// RRF constant (Cormack et al. recommend 60).
    pub rrf_k: f64,
    /// Optional MMR diversification lambda. `None` disables MMR.
    pub mmr_lambda: Option<f64>,
}

impl Default for HybridRecallConfiguration {
    fn default() -> Self {
        HybridRecallConfiguration {
            vector_weight: 0.6,
            keyword_weight: 0.4,
            rrf_k: 60.0,
            mmr_lambda: None,
        }
    }
}
