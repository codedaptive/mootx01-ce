// lattice_distance/wikidata_graph_distance_impl.rs
//
// Inherent impl of `WikidataGraphDistance`.

use std::collections::HashSet;

use super::{WikidataAdjacencyProvider, WikidataGraphDistance};

impl WikidataGraphDistance {
    pub const MAX_DEPTH: usize = 4;
    pub const NORMALIZATION_SCALE: f64 = 3.0;

    /// BFS over `provider` up to `max_depth`. Returns shortest
    /// path length or None.
    pub fn shortest_path_length(
        a: u64,
        b: u64,
        provider: &dyn WikidataAdjacencyProvider,
        max_depth: usize,
    ) -> Option<usize> {
        if a == b {
            return Some(0);
        }
        let mut visited: HashSet<u64> = HashSet::new();
        visited.insert(a);
        let mut frontier: HashSet<u64> = HashSet::new();
        frontier.insert(a);
        for depth in 1..=max_depth {
            let mut next: HashSet<u64> = HashSet::new();
            for &node in &frontier {
                for neighbor in provider.neighbors(node) {
                    if neighbor == b {
                        return Some(depth);
                    }
                    if !visited.contains(&neighbor) {
                        visited.insert(neighbor);
                        next.insert(neighbor);
                    }
                }
            }
            if next.is_empty() {
                return None;
            }
            frontier = next;
        }
        None
    }

    pub fn distance(
        a: u64,
        b: u64,
        provider: &dyn WikidataAdjacencyProvider,
        max_depth: usize,
    ) -> f64 {
        if a == 0 || b == 0 {
            return 1.0;
        }
        if a == b {
            return 0.0;
        }
        match Self::shortest_path_length(a, b, provider, max_depth) {
            Some(path_length) => 1.0 - (-(path_length as f64) / Self::NORMALIZATION_SCALE).exp(),
            None => 1.0,
        }
    }
}
