// bm25_parameters.rs: `BM25Parameters`, the BM25 hyperparameters.

/// BM25 hyperparameters. Defaults follow Robertson-Sparck Jones recommendations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BM25Parameters {
    /// Term frequency saturation constant. Default: 1.5.
    pub k1: f64,
    /// Length normalization constant. Default: 0.75.
    pub b: f64,
}

impl BM25Parameters {
    pub fn new(k1: f64, b: f64) -> Self {
        BM25Parameters { k1, b }
    }
}

impl Default for BM25Parameters {
    fn default() -> Self {
        BM25Parameters { k1: 1.5, b: 0.75 }
    }
}
