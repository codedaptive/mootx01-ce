// distillation_scorer/feature_graph.rs
//
// `FeatureGraph`: the PMI coherence graph over threshold-passing features.

use super::ExtractedFeature;

/// PMI-based feature coherence graph over the set of structural-threshold-passing features.
/// Edges exist between feature pairs whose PMI > 0 (co-occur more than chance).
#[derive(Debug, Clone)]
pub struct FeatureGraph {
    /// Threshold-passing features (V_thresh), indexed to match pmi_matrix positions.
    pub nodes: Vec<ExtractedFeature>,
    /// Symmetric PMI matrix; diagonal is 0. pmi_matrix[j][k] = PMI(f_j, f_k).
    /// Values are f32::NEG_INFINITY when joint probability is zero.
    pub pmi_matrix: Vec<Vec<f32>>,
    /// Connected components of the positive-PMI subgraph, each as an index list into nodes.
    /// Sorted by total weighted doc_frequency descending (max-weight component first).
    pub components: Vec<Vec<usize>>,
}
