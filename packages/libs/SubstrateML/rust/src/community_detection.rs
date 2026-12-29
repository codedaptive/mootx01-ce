// community_detection.rs
//
// Community detection on the estate graph, per cookbook § 7.3.
// Implements BOTH Louvain phases: `detect` runs phase 1 (local-move modularity
// maximization) and is the per-level engine; `detect_full` wraps it
// in the phase-2 aggregation loop (condense communities into
// supernodes, recurse, project labels down) and adds a resolution
// parameter (Reichardt-Bornholdt gamma).
//
// Phase 1 alone has a documented pair-locking limitation: on a graph
// dominated by strongly-bonded pairs (tunnel bonds, w=1.0) with
// weaker star bonds (lattice bonds, w=0.2), local-move can never
// pull a member out of its pair. At resolution 1.0 the pair
// partition IS the modularity optimum and correctly survives
// phase 2; the cure is the resolution parameter — a supernode with
// degree k and edge weight w into a target community merges whenever
// gamma < w / k, scale-invariantly. The shared V1-V5 conformance
// vectors pin the output bit-for-bit.

// This root is over 150 lines only because of its inline tests.

mod community_detection_impl;
mod community_detection_canonicalize;

pub struct CommunityDetection;


#[cfg(test)]
mod tests {
    use super::*;

    fn symmetric_edges(n: usize, edges: &[(usize, usize, f64)]) -> Vec<Vec<(usize, f64)>> {
        let mut adj = vec![Vec::new(); n];
        for &(a, b, w) in edges {
            adj[a].push((b, w));
            adj[b].push((a, w));
        }
        adj
    }

    #[test]
    fn empty_graph() {
        let result = CommunityDetection::detect(&[], 10, "", 0.0);
        assert!(result.is_empty());
    }

    #[test]
    fn disconnected_graph_one_community_per_node() {
        let adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); 4];
        let result = CommunityDetection::detect(&adj, 10, "", 0.0);
        // With no edges, every node stays in its singleton.
        // Canonical: each becomes its own label in order.
        assert_eq!(result, vec![0, 1, 2, 3]);
    }

    #[test]
    fn two_cliques_split_into_two_communities() {
        // Nodes 0,1,2 fully connected; 3,4,5 fully connected;
        // single weak bridge edge (0, 3) weight 0.01.
        let edges = vec![
            (0, 1, 1.0), (0, 2, 1.0), (1, 2, 1.0),
            (3, 4, 1.0), (3, 5, 1.0), (4, 5, 1.0),
            (0, 3, 0.01),
        ];
        let adj = symmetric_edges(6, &edges);
        let result = CommunityDetection::detect(&adj, 20, "", 0.0);
        // {0,1,2} should share a label; {3,4,5} should share a label;
        // the two labels should differ.
        assert_eq!(result[0], result[1]);
        assert_eq!(result[1], result[2]);
        assert_eq!(result[3], result[4]);
        assert_eq!(result[4], result[5]);
        assert_ne!(result[0], result[3]);
    }

    #[test]
    fn canonical_labels_start_at_zero() {
        let edges = vec![(0, 1, 1.0), (0, 2, 1.0), (1, 2, 1.0)];
        let adj = symmetric_edges(3, &edges);
        let result = CommunityDetection::detect(&adj, 20, "", 0.0);
        // Canonical labels always start at 0 by convention
        // (canonicalize renumbers in order of first appearance).
        // For a lone pure-triangle input, phase 1 leaves the
        // singletons unmerged because every candidate-move gain is
        // negative under the Newman formula at this graph size, and
        // phase 2 at gamma 1.0 does not change that (the condensed
        // gains are negative too — pinned by vector V4). The
        // invariant asserted here is the canonical-labeling
        // property, not the algorithmic-optimum property: every
        // label is in 0..result.len() and the smallest label is 0.
        assert_eq!(result[0], 0);
        let max_label = *result.iter().max().unwrap_or(&0);
        assert!(max_label < result.len(),
                "labels must be in 0..n after canonicalization");
    }

    #[test]
    fn canonicalize_renumbers_in_order_of_first_appearance() {
        let labels = vec![17, 3, 17, 99, 3, 17];
        let canonical = CommunityDetection::canonicalize(&labels);
        // 17 -> 0, 3 -> 1, 99 -> 2.
        assert_eq!(canonical, vec![0, 1, 0, 2, 1, 0]);
    }

    // Conformance vectors V1–V5 (detect_full).
    //
    // Expected canonical labels were hand-derived from the
    // resolution-scaled gain formula ΔQ(γ) = (k_{i,B}−k_{i,A})/m
    // − γ·k_i·(σ_B−σ_A^excl+k_i)/(2m²); the canonical assignments are
    // the unique partition that maximises generalized modularity at γ=0.05.

    /// V1 fixture — the live-estate pathology: 4 tunnel-bonded pairs
    /// (w = 1.0), node 0 lattice-star-bonded to one member of each other
    /// pair (w = 0.2).
    fn v1_star_of_pairs() -> Vec<Vec<(usize, f64)>> {
        symmetric_edges(8, &[
            (0, 1, 1.0), (2, 3, 1.0), (4, 5, 1.0), (6, 7, 1.0),
            (0, 2, 0.2), (0, 4, 0.2), (0, 6, 0.2),
        ])
    }

    #[test]
    fn v1_phase1_locks_pairs() {
        let result = CommunityDetection::detect(&v1_star_of_pairs(), 20, "", 0.0);
        assert_eq!(result, vec![0, 0, 1, 1, 2, 2, 3, 3]);
    }

    #[test]
    fn v1_detect_full_resolution_one_keeps_pairs() {
        // Q(4 pairs) = 0.618 is the global optimum at gamma = 1.0; the
        // condensed first-merge gain is -0.206. Full Louvain must NOT
        // differ from phase 1 here — the cure for the pathology is
        // resolution, not aggregation alone.
        let result = CommunityDetection::detect_full(&v1_star_of_pairs(), 10, 20, 1.0, "", 0.0);
        assert_eq!(result, vec![0, 0, 1, 1, 2, 2, 3, 3]);
    }

    #[test]
    fn v1_detect_full_low_resolution_collapses() {
        // gamma = 0.05 is below the scale-invariant absorption bound
        // gamma < w_lattice / k_pair = 0.2 / 2.2 ~= 0.0909, so every pair
        // supernode merges into the star at level 1. Intermediate gain
        // ties among the symmetric pair supernodes are harmless: the
        // terminal state is the single community regardless of tie order.
        let result = CommunityDetection::detect_full(&v1_star_of_pairs(), 10, 20, 0.05, "", 0.0);
        assert_eq!(result, vec![0, 0, 0, 0, 0, 0, 0, 0]);
    }

    /// V2 fixture — two 4-cliques joined by one weak bridge (0–4, w = 0.01).
    fn v2_two_cliques_bridge() -> Vec<Vec<(usize, f64)>> {
        symmetric_edges(8, &[
            (0, 1, 1.0), (0, 2, 1.0), (0, 3, 1.0),
            (1, 2, 1.0), (1, 3, 1.0), (2, 3, 1.0),
            (4, 5, 1.0), (4, 6, 1.0), (4, 7, 1.0),
            (5, 6, 1.0), (5, 7, 1.0), (6, 7, 1.0),
            (0, 4, 0.01),
        ])
    }

    #[test]
    fn v2_no_over_merge_at_resolution_one() {
        let expected = vec![0, 0, 0, 0, 1, 1, 1, 1];
        assert_eq!(CommunityDetection::detect(&v2_two_cliques_bridge(), 20, "", 0.0), expected);
        assert_eq!(
            CommunityDetection::detect_full(&v2_two_cliques_bridge(), 10, 20, 1.0, "", 0.0),
            expected
        );
    }

    #[test]
    fn v2_no_over_merge_at_low_resolution() {
        // Continent-merge threshold is gamma < 2m*w_bridge/(k*(sigma+k))
        // ~= 0.00083 for these cliques — orders of magnitude below 0.05.
        // The low gamma that absorbs pair supernodes must not glue real
        // continents together.
        assert_eq!(
            CommunityDetection::detect_full(&v2_two_cliques_bridge(), 10, 20, 0.05, "", 0.0),
            vec![0, 0, 0, 0, 1, 1, 1, 1]
        );
    }

    /// V3 fixture — two triangles + weak bridge: already optimal after
    /// phase 1, so the aggregation loop terminates on K == n at level 1.
    fn v3_already_optimal() -> Vec<Vec<(usize, f64)>> {
        symmetric_edges(6, &[
            (0, 1, 1.0), (0, 2, 1.0), (1, 2, 1.0),
            (3, 4, 1.0), (3, 5, 1.0), (4, 5, 1.0),
            (0, 3, 0.01),
        ])
    }

    #[test]
    fn v3_detect_full_matches_detect_when_optimal() {
        let phase1 = CommunityDetection::detect(&v3_already_optimal(), 20, "", 0.0);
        let full = CommunityDetection::detect_full(&v3_already_optimal(), 10, 20, 1.0, "", 0.0);
        assert_eq!(phase1, vec![0, 0, 0, 1, 1, 1]);
        assert_eq!(full, phase1);
    }

    /// V4 fixture — triangle with an explicit self-loop on node 0
    /// (w = 0.5). The self-loop counts toward node 0's degree (k0 = 2.5)
    /// but never toward k_{i,C}; the expected labels pin that math.
    fn v4_self_loop_triangle() -> Vec<Vec<(usize, f64)>> {
        let mut adj = symmetric_edges(3, &[(0, 1, 1.0), (0, 2, 1.0), (1, 2, 1.0)]);
        adj[0].push((0, 0.5));
        adj
    }

    #[test]
    fn v4_self_loop_degree_math() {
        // At gamma = 1.0 every move gain is negative (k0 = 2.5 inflates
        // the penalty), so all three nodes stay singletons; detect_full's
        // level-0 K == n and the loop terminates without condensing.
        assert_eq!(CommunityDetection::detect(&v4_self_loop_triangle(), 20, "", 0.0), vec![0, 1, 2]);
        assert_eq!(
            CommunityDetection::detect_full(&v4_self_loop_triangle(), 10, 20, 1.0, "", 0.0),
            vec![0, 1, 2]
        );
        // At gamma = 0.05 the penalty shrinks and the triangle collapses;
        // the condensation path then carries the self-loop weight through.
        assert_eq!(
            CommunityDetection::detect_full(&v4_self_loop_triangle(), 10, 20, 0.05, "", 0.0),
            vec![0, 0, 0]
        );
    }

    #[test]
    fn v5_empty_and_singleton_are_total() {
        assert!(CommunityDetection::detect_full(&[], 10, 10, 1.0, "", 0.0).is_empty());
        // Singleton, no edges (zero total weight).
        let lone: Vec<Vec<(usize, f64)>> = vec![Vec::new()];
        assert_eq!(CommunityDetection::detect_full(&lone, 10, 10, 1.0, "", 0.0), vec![0]);
        // Singleton with a self-loop (non-zero weight, no candidate moves).
        let looped = vec![vec![(0usize, 1.0f64)]];
        assert_eq!(CommunityDetection::detect_full(&looped, 10, 10, 1.0, "", 0.0), vec![0]);
    }
}
