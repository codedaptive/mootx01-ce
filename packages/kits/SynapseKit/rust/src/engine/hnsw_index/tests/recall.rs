// codechi:test zit
//! Recall quality against the brute-force oracle.

use super::*;

// MARK: - Recall quality

#[test]
fn recall_quality_at_threshold() {
    // Build a 200-vector corpus (enough to exercise multi-layer topology)
    // and verify HNSW finds ≥90% of the BF oracle's top-10.
    use crate::engine::float_brute_force::FloatBruteForceIndex;
    use crate::engine::metric::DenseMetric;
    use crate::engine::payload::VectorPayload;
    use crate::engine::key::VectorRecordKey;
    use crate::engine::seam::DenseIndex;

    let dim: usize = 64;
    let n: usize = 200;
    let k: usize = 10;

    // Deterministic corpus: use SplitMix64 directly for reproducibility.
    let mut rng: u64 = 0xDEADBEEF;
    let next = |rng: &mut u64| -> u64 {
        *rng = rng.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = *rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    };

    // Generate vectors as unit-normalized float32.
    let mut raw_vecs: Vec<Vec<f32>> = Vec::with_capacity(n);
    for _ in 0..n {
        let v: Vec<f32> = (0..dim)
            .map(|_| {
                // Uniform [-1, 1] from top 24 bits.
                let r = next(&mut rng);
                (r >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
            })
            .collect();
        let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        let v_norm: Vec<f32> = if norm > 0.0 {
            v.iter().map(|x| x / norm).collect()
        } else {
            v
        };
        raw_vecs.push(v_norm);
    }

    let mut hnsw = HNSWIndex::new(12345);
    let mut payloads_for_bf: Vec<VectorPayload> = Vec::with_capacity(n);
    let mut keys_for_bf: Vec<VectorRecordKey> = Vec::with_capacity(n);
    for (i, v) in raw_vecs.iter().enumerate() {
        let item_id = format!("item-{}", i);
        hnsw.insert(item_id.clone(), "m".into(), v.clone());
        payloads_for_bf.push(VectorPayload::from_f32(v));
        keys_for_bf.push(VectorRecordKey::new(&item_id, 0, "m", "1"));
    }

    let mut bf = FloatBruteForceIndex::new();
    bf.build(&payloads_for_bf, &keys_for_bf).unwrap();

    let probe_vec: Vec<f32> = raw_vecs[0].clone();
    let probe_payload = VectorPayload::from_f32(&probe_vec);

    let hnsw_results = hnsw.search(&probe_vec, "m", k).unwrap();
    let bf_results = bf.search(&probe_payload, DenseMetric::COSINE, k, None).unwrap();

    let hnsw_ids: std::collections::HashSet<&str> =
        hnsw_results.iter().map(|r| r.item_id.as_str()).collect();
    let bf_ids: std::collections::HashSet<&str> =
        bf_results.iter().map(|h| h.key.item_id.as_str()).collect();

    let overlap: usize = hnsw_ids.intersection(&bf_ids).count();
    let recall = overlap as f64 / k as f64;
    assert!(
        recall >= 0.90,
        "HNSW recall@{} = {:.2} (< 0.90); overlap={}/{}; hnsw={:?}; bf={:?}",
        k,
        recall,
        overlap,
        k,
        hnsw_results.iter().map(|r| &r.item_id).collect::<Vec<_>>(),
        bf_results.iter().map(|h| &h.key.item_id).collect::<Vec<_>>(),
    );
}
