use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;

use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_qid_adjacency(
    rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    // §8.3 Q-ID adjacency (Wikidata graph) distance — depth-4 BFS over
    // an adjacency provider (canonical primitive qid_adjacency).
    // Synthetic connected graph (spanning tree + n extra edges,
    // symmetrized — the same construction the harness vectors use);
    // one random pair per size. Cost is bounded by the depth-4
    // frontier, so this measures BFS fan-out at graded densities, not
    // whole-graph scans.
    use std::collections::{HashMap, HashSet};
    use substrate_ml::lattice_distance::{WikidataAdjacencyProvider, WikidataGraphDistance};
    struct MapAdjacency {
        adj: HashMap<u64, HashSet<u64>>,
    }
    impl WikidataAdjacencyProvider for MapAdjacency {
        fn neighbors(&self, qid: u64) -> HashSet<u64> {
            self.adj.get(&qid).cloned().unwrap_or_default()
        }
    }
    let mut out = Vec::new();
    for n in [100usize, 1_000, 10_000] {
        let mut adj: HashMap<u64, HashSet<u64>> = HashMap::new();
        for k in 1..=n {
            adj.insert(k as u64, HashSet::new());
        }
        for k in 2..=n {
            let p = 1 + (rng.next() % (k as u64 - 1));
            adj.get_mut(&(k as u64)).unwrap().insert(p);
            adj.get_mut(&p).unwrap().insert(k as u64);
        }
        for _ in 0..n {
            let u = 1 + (rng.next() % n as u64);
            let v = 1 + (rng.next() % n as u64);
            if u != v {
                adj.get_mut(&u).unwrap().insert(v);
                adj.get_mut(&v).unwrap().insert(u);
            }
        }
        let provider = MapAdjacency { adj };
        let a = 1 + (rng.next() % n as u64);
        let b = 1 + (rng.next() % n as u64);
        let t = time_loop(warmup, measure, || {
            black_box(WikidataGraphDistance::distance(
                a, b, &provider, WikidataGraphDistance::MAX_DEPTH));
        });
        out.push(make("qid_adjacency_distance", format!("n={}", n), t));
    }
    out
}
