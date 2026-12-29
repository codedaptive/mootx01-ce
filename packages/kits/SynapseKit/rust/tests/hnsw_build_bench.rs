//! HNSW rebuild benchmark (ignored by default; run in release).
//!
//! Builds an index over N vectors (default 100,000 × 384, the
//! publish-path shape) and reports build wall time plus recall@10 against an
//! exact brute-force scan over 100 held-out probes.
//!
//! Run:
//!   HNSW_BENCH_MODE=sequential|bulk \
//!   CARGO_TEST_ARGS="--release --test main -- hnsw_build_bench:: --ignored --nocapture" \
//!   make test-one DIR=packages/kits/SynapseKit/rust
//!
//! `sequential` is the per-row `insert` loop; `bulk` is
//! `HNSWIndex::build_bulk` with every available core. Optional env:
//! HNSW_BENCH_N (corpus size), HNSW_BENCH_THREADS (bulk worker count).

use std::time::Instant;
use synapsekit::engine::hnsw_index::HNSWIndex;

struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
    }
}

/// Low-intrinsic-dimension corpus, the shape real embeddings have: each
/// vector is a 24-dim latent point (uniform in [-1, 1]) projected to `dim`
/// through a fixed random matrix, plus uniform noise at 0.05 amplitude,
/// unit-normalised. The projection sums in index order, so the floats are
/// reproducible.
fn corpus(seed: u64, n: usize, dim: usize) -> Vec<Vec<f32>> {
    let latent = 24;
    let mut rng = SplitMix64(seed);
    let proj: Vec<Vec<f32>> = (0..latent)
        .map(|_| (0..dim).map(|_| rng.unit()).collect())
        .collect();
    (0..n)
        .map(|_| {
            let z: Vec<f32> = (0..latent).map(|_| rng.unit()).collect();
            let mut v = vec![0.0_f32; dim];
            for (zi, row) in z.iter().zip(&proj) {
                for j in 0..dim {
                    v[j] += zi * row[j];
                }
            }
            for x in v.iter_mut() {
                *x += 0.05 * rng.unit();
            }
            let mut sq = 0.0_f32;
            for x in &v {
                sq += x * x;
            }
            let norm = sq.sqrt();
            for x in v.iter_mut() {
                *x /= norm;
            }
            v
        })
        .collect()
}

/// Exact top-k item indices by cosine similarity (vectors are unit length).
fn exact_top_k(data: &[Vec<f32>], probe: &[f32], k: usize) -> Vec<usize> {
    let mut scored: Vec<(f32, usize)> = data
        .iter()
        .enumerate()
        .map(|(i, v)| (v.iter().zip(probe).map(|(a, b)| a * b).sum::<f32>(), i))
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
    scored.into_iter().take(k).map(|(_, i)| i).collect()
}

#[test]
#[ignore]
fn hnsw_rebuild_bench() {
    let n: usize = std::env::var("HNSW_BENCH_N").ok().and_then(|s| s.parse().ok()).unwrap_or(100_000);
    let mode = std::env::var("HNSW_BENCH_MODE").unwrap_or_else(|_| "sequential".into());
    let dim = 384;
    let q = 100;
    let k = 10;

    let all = corpus(0xBE7C4, n + q, dim);
    let (data, probes) = all.split_at(n);
    let ids: Vec<String> = (0..n).map(|i| format!("{i}")).collect();

    let t0 = Instant::now();
    let mut idx = HNSWIndex::new_default();
    match mode.as_str() {
        "sequential" => {
            for (i, v) in data.iter().enumerate() {
                idx.insert(ids[i].clone(), "m".into(), v.clone());
            }
        }
        "bulk" => {
            let threads: usize = std::env::var("HNSW_BENCH_THREADS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(synapsekit::engine::hnsw_index::default_build_threads);
            println!("HNSW_BENCH bulk threads={threads}");
            let items = data
                .iter()
                .enumerate()
                .map(|(i, v)| (ids[i].clone(), "m".to_string(), v.clone()))
                .collect();
            idx.build_bulk(items, threads);
        }
        other => panic!("unknown HNSW_BENCH_MODE {other}"),
    }
    let build_s = t0.elapsed().as_secs_f64();

    let mut hits = 0usize;
    let t1 = Instant::now();
    for p in probes {
        let truth = exact_top_k(data, p, k);
        let got: std::collections::HashSet<usize> = idx
            .search(p, "m", k)
            .expect("search")
            .into_iter()
            .map(|m| m.item_id.parse::<usize>().unwrap())
            .collect();
        hits += truth.iter().filter(|i| got.contains(i)).count();
    }
    let recall = hits as f64 / (q * k) as f64;
    println!(
        "HNSW_BENCH rust mode={mode} n={n} dim={dim} build_s={build_s:.2} recall@10={recall:.4} eval_s={:.1}",
        t1.elapsed().as_secs_f64()
    );
}
