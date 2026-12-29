// eigenvalue_centrality.rs
//
// Eigenvalue centrality on the estate graph, per cookbook § 7.2.
//
// Directed-graph convention:
//
//   Computes AUTHORITY CENTRALITY via A^T @ x:
//
//       x_{k+1} = A^T @ x_k / ||A^T @ x_k||_2
//
//   where adjacency[i] lists edges OUT OF node i. The inner loop
//   `x_next[j] += w * x[i]` for edge i→j accumulates at j the
//   weighted influence of all nodes pointing TO j — the authority
//   interpretation. A node scores highly when many high-scoring
//   nodes point to it.
//
//   This is the correct semantic for cognitive-recall keystones:
//   a row is central when many other rows reference it, not when it
//   references many others. The directed conformance vector pins this.
//
//   For undirected graphs (A = A^T), hub and authority are identical;
//   symmetrize before calling if undirected centrality is needed.

mod eigenvalue_centrality_impl;

pub struct EigenvalueCentrality;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directed_chain_authority_at_tail() {
        let adj = vec![vec![(1, 1.0)], vec![(2, 1.0)], vec![(3, 1.0)], vec![]];
        let scores = EigenvalueCentrality::compute(&adj, 300, 1e-9, "", 0.0);
        assert_eq!(scores.len(), 4);
        assert!(scores[3] > scores[2]);
        assert!(scores[2] > scores[1]);
        assert!(scores[1] > scores[0]);
    }

    #[test]
    fn conformance_vector_ordering() {
        let adj = vec![vec![(1, 1.0), (2, 1.0), (3, 1.0)], vec![(2, 1.0)], vec![], vec![(2, 1.0)]];
        let scores = EigenvalueCentrality::compute(&adj, 300, 1e-9, "", 0.0);
        assert!(scores[2] > scores[0]);
        assert!(scores[2] > scores[1]);
        assert!(scores[2] > scores[3]);
    }

    #[test]
    fn empty_graph_yields_empty_vector() {
        let result = EigenvalueCentrality::compute(&[], 100, 1.0e-6, "", 0.0);
        assert!(result.is_empty());
    }

    #[test]
    fn isolated_graph_yields_uniform_centrality() {
        // No edges: norm collapses, return uniform.
        let adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); 5];
        let result = EigenvalueCentrality::compute(&adj, 100, 1.0e-6, "", 0.0);
        let expected = 1.0 / 5.0_f64.sqrt();
        for v in &result {
            assert!((v - expected).abs() < 1e-9);
        }
    }

    #[test]
    fn star_graph_centers_on_hub() {
        // Star: node 0 is hub with edges TO four leaves; the
        // dominant eigenvector under undirected-symmetric A has
        // the hub at sqrt(1/2) and leaves at sqrt(1/8) each.
        // Build symmetric adjacency.
        let n = 5;
        let mut adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
        for leaf in 1..n {
            adj[0].push((leaf, 1.0));
            adj[leaf].push((0, 1.0));
        }
        let result = EigenvalueCentrality::compute(&adj, 200, 1.0e-9, "", 0.0);
        // Hub should be most central.
        let hub = result[0].abs();
        for leaf_score in &result[1..n] {
            assert!(hub > leaf_score.abs());
        }
        // All four leaves equally central (by symmetry).
        for i in 2..n {
            assert!((result[i].abs() - result[1].abs()).abs() < 1e-6);
        }
    }

    #[test]
    fn normalized_to_unit_length() {
        // Triangle, symmetric.
        let mut adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); 3];
        adj[0].push((1, 1.0));
        adj[1].push((0, 1.0));
        adj[1].push((2, 1.0));
        adj[2].push((1, 1.0));
        adj[0].push((2, 1.0));
        adj[2].push((0, 1.0));
        let result = EigenvalueCentrality::compute(&adj, 200, 1.0e-9, "", 0.0);
        let mut sum_sq = 0.0;
        for v in &result {
            sum_sq += v * v;
        }
        assert!((sum_sq - 1.0).abs() < 1e-6);
    }

    #[test]
    fn weight_scaling_preserves_direction() {
        // Multiplying every edge weight by c should leave the
        // normalized eigenvector unchanged.
        let mut adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); 4];
        adj[0].push((1, 1.0));
        adj[1].push((2, 1.0));
        adj[2].push((3, 1.0));
        adj[3].push((0, 1.0));
        let result_unit = EigenvalueCentrality::compute(&adj, 300, 1.0e-9, "", 0.0);

        let mut adj_scaled = adj.clone();
        for edges in adj_scaled.iter_mut() {
            for e in edges.iter_mut() {
                e.1 *= 7.5;
            }
        }
        let result_scaled = EigenvalueCentrality::compute(&adj_scaled, 300, 1.0e-9, "", 0.0);

        for i in 0..4 {
            assert!((result_unit[i].abs() - result_scaled[i].abs()).abs() < 1e-6);
        }
    }
}
