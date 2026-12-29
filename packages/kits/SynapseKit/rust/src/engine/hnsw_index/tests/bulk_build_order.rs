// codechi:test zit
//! The content-stable bulk build order.

use super::*;

// MARK: - Content-stable bulk build order

/// Bulk path: same rows, two different arrival orders → identical graph.
///
/// `compact()` (and `VectorStore::rebuild_hnsw_index`, which applies the
/// same ordering before insertion) sorts rows by
/// (fnv1a64(payload bytes) ASC, item_id ASC) before inserting, so a bulk
/// rebuild from the same row set is order-independent.
#[test]
fn bulk_rebuild_is_content_stable_across_arrival_orders() {
    // SplitMix64 (same algorithm as the index RNG) for deterministic vectors.
    let mut rng: u64 = 7;
    let next = |state: &mut u64| -> u64 {
        *state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    };
    let dim = 8;
    let n = 60;
    let corpus: Vec<(String, Vec<f32>)> = (0..n)
        .map(|i| {
            let mut v: Vec<f32> = (0..dim)
                .map(|_| (next(&mut rng) >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0)
                .collect();
            let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
            if norm > 0.0 {
                for x in v.iter_mut() {
                    *x /= norm;
                }
            }
            (format!("item-{:03}", i), v)
        })
        .collect();

    // Arrival order 1: natural. Arrival order 2: reversed. Both consume the
    // same number of RNG draws before compact(), so the level-assignment
    // sequence at rebuild time is identical — any graph difference can only
    // come from insertion ORDER.
    let mut idx1 = make_index();
    for (id, v) in &corpus {
        idx1.insert(id.clone(), "model-x".into(), v.clone());
    }
    idx1.compact();

    let mut idx2 = make_index();
    for (id, v) in corpus.iter().rev() {
        idx2.insert(id.clone(), "model-x".into(), v.clone());
    }
    idx2.compact();

    // Graph identity: row-for-row identical (node_id, layer, neighbour blob).
    let rows1 = idx1.graph_rows();
    let rows2 = idx2.graph_rows();
    assert_eq!(rows1.len(), rows2.len(), "graph row counts differ");
    for (r1, r2) in rows1.iter().zip(rows2.iter()) {
        assert_eq!(r1.node_id, r2.node_id, "node order differs");
        assert_eq!(r1.layer, r2.layer, "layer structure differs");
        assert_eq!(
            r1.neighbours_blob, r2.neighbours_blob,
            "neighbour list differs for node {} layer {}",
            r1.node_id, r1.layer
        );
    }

    // Probe identity: identical (item_id, distance) sequence from both graphs.
    let mut prng: u64 = 99;
    let mut probe: Vec<f32> = (0..dim)
        .map(|_| (next(&mut prng) >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0)
        .collect();
    let p_norm: f32 = probe.iter().map(|x| x * x).sum::<f32>().sqrt();
    if p_norm > 0.0 {
        for x in probe.iter_mut() {
            *x /= p_norm;
        }
    }
    let h1 = idx1.search(&probe, "model-x", 10).unwrap();
    let h2 = idx2.search(&probe, "model-x", 10).unwrap();
    let seq1: Vec<(String, i32)> = h1.iter().map(|m| (m.item_id.clone(), m.distance)).collect();
    let seq2: Vec<(String, i32)> = h2.iter().map(|m| (m.item_id.clone(), m.distance)).collect();
    assert_eq!(seq1, seq2, "probe result sequences differ");
}
