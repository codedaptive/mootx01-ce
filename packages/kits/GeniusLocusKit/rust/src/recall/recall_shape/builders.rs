// RecallShape construction: the frontier bounds, `new` and the `with_*` builders.

use std::collections::HashMap;
use std::collections::HashSet;

use super::RecallShape;

impl RecallShape {
    /// Inclusive lower bound for any `frontier_k` override (mirrors the
    /// coordinator's `frontier_k` floor).
    pub const FRONTIER_K_FLOOR: usize = 64;
    /// Inclusive upper bound for any `frontier_k` override (mirrors the
    /// coordinator's `frontier_k` ceiling).
    pub const FRONTIER_K_CEILING: usize = 256;

    /// Construct a shape from a signed lane-weight map and optional pool override.
    /// `anti_similar_lanes` defaults to empty (every lane nearest); use
    /// `with_anti_similar_lanes` to set it.
    pub fn new(lane_weights: HashMap<String, f32>, frontier_k: Option<usize>) -> Self {
        Self {
            lane_weights,
            anti_similar_lanes: HashSet::new(),
            frontier_k,
            binary_metric: "hamming".to_string(),
            float_metric: "cosine".to_string(),
            matrix_weighting: "counts".to_string(),
            formula: None,
            formula_parameters: HashMap::new(),
        }
    }

    /// Name the Ranker formula this shape selects.
    pub fn with_formula(mut self, formula: &str) -> Self {
        self.formula = Some(formula.to_string());
        self
    }

    /// Parameter overrides for the selected formula.
    pub fn with_formula_parameters(mut self, parameters: HashMap<String, f32>) -> Self {
        self.formula_parameters = parameters;
        self
    }

    /// The formula this shape selects, when it names a known one.
    pub fn resolved_formula(&self) -> Option<crate::recall_ranker::RecallFormula> {
        self.formula.as_deref().and_then(crate::recall_ranker::RecallFormula::parse)
    }

    /// Builder: select the matrix-signal weighting ("counts" | "decayed").
    /// Unknown values degrade to counts at the read site.
    pub fn with_matrix_weighting(mut self, weighting: &str) -> Self {
        self.matrix_weighting = weighting.to_string();
        self
    }

    /// Builder: select the binary-lane metric ("hamming" | "jaccard").
    /// Unknown values degrade to Hamming at the read site.
    pub fn with_binary_metric(mut self, metric: &str) -> Self {
        self.binary_metric = metric.to_string();
        self
    }

    /// Builder: select the float-lane metric ("cosine" | "l2" | "dot").
    /// Unknown values degrade to cosine at the read site.
    pub fn with_float_metric(mut self, metric: &str) -> Self {
        self.float_metric = metric.to_string();
        self
    }

    /// Builder: set the dense lane keys (`"dense:<modelID>"`) that invert their
    /// objective to FARTHEST (anti-similarity). Distinct from a negative weight;
    /// the two compose. Returns `self` for chaining.
    pub fn with_anti_similar_lanes(mut self, lanes: HashSet<String>) -> Self {
        self.anti_similar_lanes = lanes;
        self
    }
}
