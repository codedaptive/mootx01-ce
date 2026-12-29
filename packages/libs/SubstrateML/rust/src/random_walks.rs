// random_walks.rs
//
// Random walks with restart on the estate graph, per cookbook § 7.4.
//
// `walk` operates over densely-indexed adjacency (used by NeuronKit's
// spreading_activation and the conformance harness). `walk_with_restart`
// operates in RowId space (used by CognitionKit's `recall_exploratory`
// recipe — `packages/kits/CognitionKit/rust/src/exploratory_recall_recipe.rs`).
//
// Markov kernel preconditions (enforced at entry of walk(); violations panic):
//   - Every neighbor index must be in [0, N) where N = adjacency.len().
//   - Every edge weight must be finite and >= 0.
//   - sample_weighted() panics on an empty neighbor list.
//
// This root is over 150 lines only because of its inline tests.

mod random_walks_impl;
mod split_mix64;
mod split_mix64_impl;

pub use split_mix64::SplitMix64;

pub struct RandomWalks;

#[cfg(test)]
use std::collections::HashMap;
#[cfg(test)]
use substrate_types::row::RowId;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symmetric_positive_weights_accepted() {
        let adj = vec![vec![(1, 1.0)], vec![(0, 1.0), (2, 1.0)], vec![(1, 1.0), (3, 1.0)], vec![(2, 1.0)]];
        let w = RandomWalks::walk(&adj, 0, 10, 0.15, 0xDEADBEEF);
        assert_eq!(w.len(), 10);
        assert_eq!(w[0], 0);
        for node in w { assert!(node < 4); }
    }

    #[test]
    fn single_node_graph_accepted() {
        let w = RandomWalks::walk(&[vec![]], 0, 5, 0.0, 42);
        assert_eq!(w.len(), 5);
        for node in w { assert_eq!(node, 0); }
    }

    #[test]
    fn mixed_zero_positive_weights_accepted() {
        let adj = vec![vec![(1, 0.0), (2, 2.0)], vec![(0, 1.0)], vec![(0, 1.0)]];
        let w = RandomWalks::walk(&adj, 0, 8, 0.0, 99);
        assert_eq!(w.len(), 8);
        for node in w { assert!(node < 3); }
    }

    #[test]
    fn sample_weighted_non_empty_positive_accepted() {
        let mut rng = SplitMix64::new(1234);
        let pick = RandomWalks::sample_weighted(&[(0, 1.0), (1, 3.0), (2, 0.5)], &mut rng);
        assert!(pick == 0 || pick == 1 || pick == 2);
    }

    fn symmetric_edges(n: usize, edges: &[(usize, usize, f64)]) -> Vec<Vec<(usize, f64)>> {
        let mut adj = vec![Vec::new(); n];
        for &(a, b, w) in edges {
            adj[a].push((b, w));
            adj[b].push((a, w));
        }
        adj
    }

    #[test]
    fn walk_starts_at_start_and_respects_length() {
        let edges = vec![(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0)];
        let adj = symmetric_edges(4, &edges);
        let w = RandomWalks::walk(&adj, 0, 10, 0.15, 0xDEAD_BEEF_CAFE_F00D);
        assert_eq!(w.len(), 10);
        assert_eq!(w[0], 0);
        for &node in &w {
            assert!(node < 4);
        }
    }

    #[test]
    fn determinism_same_seed_same_walk() {
        let edges = vec![(0, 1, 1.0), (0, 2, 1.0), (1, 2, 1.0), (2, 3, 1.0)];
        let adj = symmetric_edges(4, &edges);
        let seed = 0xCAFE_BABE_DEAD_BEEF;
        let w1 = RandomWalks::walk(&adj, 0, 20, 0.15, seed);
        let w2 = RandomWalks::walk(&adj, 0, 20, 0.15, seed);
        assert_eq!(w1, w2);
    }

    #[test]
    fn restart_prob_one_minus_epsilon_returns_to_start_often() {
        let edges = vec![(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0)];
        let adj = symmetric_edges(4, &edges);
        let w = RandomWalks::walk(&adj, 0, 100, 0.99, 42);
        // Most steps should be at start (0) due to high restart prob.
        let starts: usize = w.iter().filter(|&&n| n == 0).count();
        assert!(starts > 80, "expected many restarts to start, got {}", starts);
    }

    #[test]
    fn dead_end_restarts_to_start() {
        // Node 0 connected only to node 1 (which has no other edges).
        let edges = vec![(0, 1, 1.0)];
        let adj = symmetric_edges(2, &edges);
        let w = RandomWalks::walk(&adj, 0, 20, 0.0, 0x1234_5678);
        // Walk oscillates 0 → 1 → 0 → 1 ... because 1's only
        // neighbor is 0 and 0's only neighbor is 1.
        for &node in &w {
            assert!(node == 0 || node == 1);
        }
    }

    #[test]
    fn uniform_fallback_when_all_weights_zero() {
        // Edges with zero weight: sample_weighted falls back to
        // uniform random pick.
        let mut rng = SplitMix64::new(7);
        let neighbors = vec![(0usize, 0.0), (1usize, 0.0), (2usize, 0.0)];
        let pick = RandomWalks::sample_weighted(&neighbors, &mut rng);
        assert!(pick < 3);
    }

    // walk_with_restart tests.

    fn make_row_id(n: u128) -> RowId {
        RowId(n)
    }

    // WR-1: seed always appears in visits; total visits == steps.
    #[test]
    fn walk_with_restart_seed_visits_and_step_count() {
        let seed = make_row_id(1);
        let a = make_row_id(2);
        let b = make_row_id(3);
        let mut adj = HashMap::new();
        adj.insert(seed, vec![a]);
        adj.insert(a, vec![b]);
        adj.insert(b, vec![seed]);

        let visits = RandomWalks::walk_with_restart(seed, 100, 0.15, 0xCAFE_BABE_DEAD_BEEF, &adj);
        let total: u64 = visits.values().sum();
        assert_eq!(total, 100, "total visits must equal steps");
        assert!(visits.contains_key(&seed), "seed always appears in visits");
    }

    // WR-2: determinism — same inputs, same visit map.
    #[test]
    fn walk_with_restart_is_deterministic() {
        let seed = make_row_id(10);
        let a = make_row_id(20);
        let mut adj = HashMap::new();
        adj.insert(seed, vec![a]);
        adj.insert(a, vec![seed]);
        let first = RandomWalks::walk_with_restart(seed, 500, 0.15, 0xDEAD_BEEF, &adj);
        let second = RandomWalks::walk_with_restart(seed, 500, 0.15, 0xDEAD_BEEF, &adj);
        assert_eq!(first, second, "same seed and adjacency must produce identical visits");
    }

    // WR-3: restart_probability=0.99 keeps the walk near the seed.
    #[test]
    fn walk_with_restart_high_probability_stays_near_seed() {
        let seed = make_row_id(1);
        let a = make_row_id(2);
        let mut adj = HashMap::new();
        adj.insert(seed, vec![a]);
        adj.insert(a, vec![make_row_id(3)]);
        let visits = RandomWalks::walk_with_restart(seed, 1000, 0.99, 42, &adj);
        let seed_visits = visits.get(&seed).copied().unwrap_or(0);
        // With p=0.99 restart the walk spends almost all steps at seed.
        assert!(seed_visits > 900, "high restart prob keeps walk at seed; got {seed_visits}");
    }

    // WR-4: dead end in adjacency restarts to seed.
    #[test]
    fn walk_with_restart_dead_end_restarts_to_seed() {
        let seed = make_row_id(1);
        let isolated = make_row_id(99);
        // Isolated node: present in adjacency with an empty neighbor list.
        let mut adj = HashMap::new();
        adj.insert(seed, vec![isolated]);
        adj.insert(isolated, vec![]);
        // With restart_probability=0 the walk must go seed→isolated→(dead
        // end)→seed→isolated→... Never leaves these two nodes.
        let visits = RandomWalks::walk_with_restart(seed, 100, 0.0, 7, &adj);
        for &node in visits.keys() {
            assert!(node == seed || node == isolated, "unexpected node {node:?}");
        }
    }

    // WR-5: pins the exact visit map for these inputs, matching the Swift twin.
    //
    // Graph: 1→2, 2→3, 3→1. Seed=1, steps=1000, restart=0.15, rng=0xCAFEBABEDEADBEEF.
    #[test]
    fn walk_with_restart_canonical_fixture() {
        let seed = make_row_id(1);
        let b = make_row_id(2);
        let c = make_row_id(3);
        let mut adj = HashMap::new();
        adj.insert(seed, vec![b]);
        adj.insert(b, vec![c]);
        adj.insert(c, vec![seed]);
        let visits = RandomWalks::walk_with_restart(seed, 1000, 0.15, 0xCAFE_BABE_DEAD_BEEF, &adj);
        assert_eq!(visits, HashMap::from([(seed, 386u64), (b, 333), (c, 281)]));
    }
}
