//! HNSW build tests: stored-norm identity and deterministic parallel bulk build.
//!
//! Two properties are proven here, both through the public `HNSWIndex` API.
//!
//! 1. STORED NORM. Each node's norm is computed once at insert and reused by every
//!    distance call; the sequential `insert` path must produce the same graph and
//!    search results as recomputing it per call. `sequential_build_matches_golden`
//!    pins a digest of the serialised graph plus a probe-result sequence.
//!
//! 2. PARALLEL BULK BUILD (deterministic). `HNSWIndex::build_bulk` builds in
//!    fixed batches whose candidate search runs on worker threads. The graph
//!    must be identical across repeated runs and across thread counts.
//!
//! The bit-for-bit distance identity (stored norm vs recomputed norm) is a
//! unit test (`engine/hnsw_index/tests/stored_norm.rs`) of the private distance
//! function in `engine/hnsw_index/node_distance.rs`.

mod sequential_build;
mod bulk_build;

use synapsekit::engine::hnsw_index::{GraphRow, HNSWIndex};

/// SplitMix64, the same generator the index uses for levels.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    /// Uniform f32 in [-1, 1) from the top 24 bits.
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
    }
}

/// Deterministic clustered corpus: `n` vectors of `dim` floats, each a random
/// cluster centre plus uniform noise, unit-normalised. Clustered rather than
/// uniform because real embeddings are clustered; a uniform cloud in high
/// dimension has no near neighbours worth finding.
fn corpus(seed: u64, n: usize, dim: usize, clusters: usize) -> Vec<Vec<f32>> {
    let mut rng = SplitMix64(seed);
    let centres: Vec<Vec<f32>> = (0..clusters)
        .map(|_| (0..dim).map(|_| rng.unit()).collect())
        .collect();
    (0..n)
        .map(|_| {
            let c = &centres[(rng.next() % clusters as u64) as usize];
            let mut v: Vec<f32> = c.iter().map(|&x| x + 0.6 * rng.unit()).collect();
            let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
            if norm > 0.0 {
                for x in v.iter_mut() {
                    *x /= norm;
                }
            }
            v
        })
        .collect()
}

/// FNV-1a 64 folded over every byte of the serialised graph rows.
fn graph_digest(rows: &[GraphRow]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut eat = |bytes: &[u8]| {
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    for r in rows {
        eat(&r.node_idx.to_le_bytes());
        eat(r.node_id.as_bytes());
        eat(&(r.layer as u64).to_le_bytes());
        eat(&r.neighbours_blob);
    }
    h
}

/// FNV-1a 64 over the (item_id, distance) sequence of `k`-NN searches for
/// every probe.
fn search_digest(idx: &HNSWIndex, probes: &[Vec<f32>], k: usize) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for p in probes {
        for m in idx.search(p, "m", k).expect("search") {
            for &b in m.item_id.as_bytes().iter().chain(m.distance.to_le_bytes().iter()) {
                h ^= b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
        }
    }
    h
}
