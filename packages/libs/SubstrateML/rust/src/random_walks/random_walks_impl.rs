// random_walks/random_walks_impl.rs
//
// Inherent impl of `RandomWalks`.

use std::collections::HashMap;

use substrate_types::row::RowId;

use super::{RandomWalks, SplitMix64};

impl RandomWalks {
    pub const DEFAULT_RESTART_PROB: f64 = 0.15;

    pub fn walk(
        adjacency: &[Vec<(usize, f64)>],
        start: usize,
        length: usize,
        restart_prob: f64,
        seed: u64,
    ) -> Vec<usize> {
        assert!(start < adjacency.len(), "start row out of range");
        assert!(length >= 1, "length must be at least 1");
        assert!(
            (0.0..1.0).contains(&restart_prob),
            "restart_prob must be in [0, 1)"
        );

        // Validate the Markov kernel: neighbor indices in [0, N) and
        // all edge weights finite and >= 0.
        let n = adjacency.len();
        for (row, neighbors) in adjacency.iter().enumerate() {
            for (edge_idx, &(neighbor, weight)) in neighbors.iter().enumerate() {
                assert!(
                    neighbor < n,
                    "adjacency[{}][{}].neighbor {} is out of range [0, {})",
                    row, edge_idx, neighbor, n
                );
                assert!(
                    weight.is_finite(),
                    "adjacency[{}][{}].weight is not finite ({})",
                    row, edge_idx, weight
                );
                assert!(
                    weight >= 0.0,
                    "adjacency[{}][{}].weight is negative ({})",
                    row, edge_idx, weight
                );
            }
        }

        let mut rng = SplitMix64::new(seed);
        let mut visited = Vec::with_capacity(length);
        let mut current = start;
        for _ in 0..length {
            visited.push(current);
            let next = if Self::uniform01(&mut rng) < restart_prob {
                start
            } else {
                let neighbors = &adjacency[current];
                if neighbors.is_empty() {
                    start
                } else {
                    Self::sample_weighted(neighbors, &mut rng)
                }
            };
            current = next;
        }
        visited
    }

    pub fn sample_weighted(neighbors: &[(usize, f64)], rng: &mut SplitMix64) -> usize {
        assert!(!neighbors.is_empty(), "sample_weighted requires a non-empty neighbor list");
        let total: f64 = neighbors.iter().map(|&(_, w)| if w > 0.0 { w } else { 0.0 }).sum();
        if total <= 0.0 {
            let idx = (rng.next() % neighbors.len() as u64) as usize;
            return neighbors[idx].0;
        }
        let pick = Self::uniform01(rng) * total;
        let mut acc = 0.0;
        for &(j, w) in neighbors {
            if w > 0.0 {
                acc += w;
                if pick <= acc {
                    return j;
                }
            }
        }
        neighbors.last().unwrap().0
    }

    #[inline]
    pub fn uniform01(rng: &mut SplitMix64) -> f64 {
        let bits = rng.next() >> 11;
        bits as f64 * (1.0_f64 / (1u64 << 53) as f64)
    }

    /// Random walk with restart aggregating visits by RowId. The CognitionKit
    /// `recall_exploratory` recipe (`exploratory_recall_recipe.rs`) is the
    /// live consumer of this function.
    ///
    /// Takes a `HashMap<RowId, Vec<RowId>>` adjacency (unweighted; each
    /// neighbor is one uniform-weight edge) rather than the indexed
    /// form, because the cognition tier works in RowId space, not in
    /// densely-numbered graph nodes. The walk uses a uniform-random
    /// neighbor pick (no weight) and restarts to `seed` on each step
    /// with probability `restart_probability`.
    ///
    /// Returns a `HashMap<RowId, u64>` mapping visited RowIds to visit counts.
    ///
    /// Preconditions:
    ///   - `steps >= 1`
    ///   - `restart_probability` in [0, 1)
    pub fn walk_with_restart(
        seed: RowId,
        steps: usize,
        restart_probability: f32,
        rng_seed: u64,
        adjacency: &HashMap<RowId, Vec<RowId>>,
    ) -> HashMap<RowId, u64> {
        assert!(steps >= 1, "steps must be at least 1");
        assert!(
            (0.0..1.0).contains(&restart_probability),
            "restart_probability must be in [0, 1)"
        );
        let mut rng = SplitMix64::new(rng_seed);
        let mut visits: HashMap<RowId, u64> = HashMap::new();
        let mut current = seed;
        for _ in 0..steps {
            *visits.entry(current).or_insert(0) += 1;
            let restart = Self::uniform01(&mut rng) < f64::from(restart_probability);
            if restart {
                current = seed;
            } else if let Some(neighbors) = adjacency.get(&current) {
                if !neighbors.is_empty() {
                    let idx = (rng.next() % neighbors.len() as u64) as usize;
                    current = neighbors[idx];
                } else {
                    current = seed; // dead end ⇒ restart
                }
            } else {
                current = seed; // no adjacency entry ⇒ restart
            }
        }
        visits
    }
}
