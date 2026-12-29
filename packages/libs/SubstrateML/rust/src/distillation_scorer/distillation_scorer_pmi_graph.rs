// distillation_scorer/distillation_scorer_pmi_graph.rs
//
// The PMI coherence graph of `DistillationScorer` (mirrors DistillationScorer+PMIGraph.swift).

use super::{DistillationScorer, ExtractedFeature, FeatureGraph};

impl DistillationScorer {
    /// Build the PMI feature coherence graph over threshold-passing features per §4.
    ///
    /// PMI(f_j, f_k) = log₂(p(j∧k) / (p(j) × p(k))).
    /// An edge exists iff PMI > 0 — features co-occur more than their individual
    /// frequencies would predict, indicating semantic relatedness.
    ///
    /// Connected components are sorted by total weighted doc_frequency descending
    /// so components[0] is always the dominant semantic cluster.
    ///
    /// - `threshold_features`: V_thresh — features that passed the structural (recurrence) threshold.
    /// - `incidence_matrix`: Row i column j is true iff threshold_features[j] ∈ memory i.
    /// - `m`: Number of memories in the cluster.
    pub fn build_pmi_graph(
        threshold_features: &[ExtractedFeature],
        incidence_matrix: &[Vec<bool>],
        m: usize,
    ) -> FeatureGraph {
        let n = threshold_features.len();
        if n == 0 || m == 0 {
            return FeatureGraph {
                nodes: threshold_features.to_vec(),
                pmi_matrix: vec![],
                components: vec![],
            };
        }

        // Reject too few rows or any short row; retain nodes but omit the matrix and components.
        // The first m rows are indexed below, so undersized inputs could otherwise panic.
        if incidence_matrix.len() < m || incidence_matrix.iter().any(|row| row.len() < n) {
            return FeatureGraph {
                nodes: threshold_features.to_vec(),
                pmi_matrix: vec![],
                components: vec![],
            };
        }

        let m_f = m as f32;

        // Compute marginal probabilities p(j) = df(f_j) from incidence columns
        let mut p_marginal = vec![0.0_f32; n];
        for j in 0..n {
            let mut count: f32 = 0.0;
            for row in &incidence_matrix[..m] {
                if row[j] {
                    count += 1.0;
                }
            }
            p_marginal[j] = count / m_f;
        }

        // Compute PMI matrix and positive-edge adjacency
        let mut pmi = vec![vec![0.0_f32; n]; n];
        let mut adjacency = vec![vec![false; n]; n];

        for j in 0..n {
            for k in (j + 1)..n {
                // Joint probability: fraction of memories containing both features
                let mut joint_count: f32 = 0.0;
                for row in &incidence_matrix[..m] {
                    if row[j] && row[k] {
                        joint_count += 1.0;
                    }
                }
                let p_joint = joint_count / m_f;
                let p_product = p_marginal[j] * p_marginal[k];

                // PMI = log₂(p(j∧k) / (p(j)·p(k))); NEG_INFINITY when joint = 0
                let pmi_value: f32 = if p_joint > 0.0 && p_product > 0.0 {
                    (p_joint / p_product).log2()
                } else {
                    f32::NEG_INFINITY
                };

                pmi[j][k] = pmi_value;
                pmi[k][j] = pmi_value; // symmetric

                if pmi_value > 0.0 {
                    adjacency[j][k] = true;
                    adjacency[k][j] = true;
                }
            }
        }

        // Find connected components via DFS, then sort by total weighted doc_frequency
        let mut components = Self::find_connected_components(n, &adjacency);
        components.sort_by(|a, b| {
            let w_a: f32 = a.iter().map(|&i| threshold_features[i].weighted_doc_frequency).sum();
            let w_b: f32 = b.iter().map(|&i| threshold_features[i].weighted_doc_frequency).sum();
            w_b.partial_cmp(&w_a).unwrap_or(std::cmp::Ordering::Equal)
        });

        FeatureGraph {
            nodes: threshold_features.to_vec(),
            pmi_matrix: pmi,
            components,
        }
    }

    // MARK: - Private helpers

    /// DFS-based connected component discovery over a symmetric adjacency matrix.
    /// O(n²) for n nodes — acceptable for |V_thresh| ≤ 150.
    fn find_connected_components(node_count: usize, adjacency: &[Vec<bool>]) -> Vec<Vec<usize>> {
        let mut visited = vec![false; node_count];
        let mut components: Vec<Vec<usize>> = Vec::new();

        for start in 0..node_count {
            if visited[start] {
                continue;
            }
            let mut component: Vec<usize> = Vec::new();
            let mut stack = vec![start];
            while let Some(node) = stack.pop() {
                if visited[node] {
                    continue;
                }
                visited[node] = true;
                component.push(node);
                for neighbor in 0..node_count {
                    if !visited[neighbor] && adjacency[node][neighbor] {
                        stack.push(neighbor);
                    }
                }
            }
            components.push(component);
        }
        components
    }
}
