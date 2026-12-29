// codechi:test rit
//! MIH agrees with brute force after a bulk import; a mixed binary and float batch.

use super::*;

// ── (d) MIH == BruteForce after a bulk-imported corpus ───────────────────────

// slow: MIH allows max(n, 2^20) mask evaluations per query before fallback;
// shrinking this 400-row corpus does not lower that budget. Keep all 15
// seed/k cases; 8-20 s alone (serial runs, 2026-11-05, debug build).
#[test]
fn mih_agrees_with_brute_force_after_bulk_import() {
    use synapsekit::engine::mih::MIHBandCount;

    let storage_bf: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage_bf);
    let bf = VectorStore::new_with_threshold(storage_bf, None, 1_000_000, MIHBandCount::M16);

    let storage_mih: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage_mih);
    let mih = VectorStore::new_with_threshold(storage_mih, None, 50, MIHBandCount::M16);

    let n = 400usize;
    let batch: Vec<VectorPayloadInput> = (0..n).map(binary_input).collect();
    bf.add_payloads(&batch).expect("bf add");
    mih.add_payloads(&batch).expect("mih add");

    for seed in [0usize, 11, 199, 333, 399] {
        for k in [1usize, 5, 10] {
            let a = bf.find_nearest(&engram(seed), "minilm", k).expect("bf find");
            let b = mih.find_nearest(&engram(seed), "minilm", k).expect("mih find");
            let a_ids: Vec<&str> = a.iter().map(|m| m.item_id.as_str()).collect();
            let b_ids: Vec<&str> = b.iter().map(|m| m.item_id.as_str()).collect();
            assert_eq!(a_ids, b_ids, "seed={seed} k={k} itemID order");
            let a_d: Vec<i32> = a.iter().map(|m| m.distance).collect();
            let b_d: Vec<i32> = b.iter().map(|m| m.distance).collect();
            assert_eq!(a_d, b_d, "seed={seed} k={k} distances");
        }
    }
}

// ── (e) Mixed binary + float batch ───────────────────────────────────────────

#[test]
fn mixed_binary_and_float_batch() {
    use synapsekit::engine::mih::MIHBandCount;

    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_with_threshold(storage, None, 1_000_000, MIHBandCount::M16);

    // Each float vector is unique (the i-th component dominates) so the
    // self-match is unambiguous under cosine ordering by distance, vec_hash, then full key.
    let float_vec = |i: usize| -> Vec<f32> {
        let mut v = vec![0.1f32; 8];
        v[i % 8] = i as f32 + 10.0;
        v
    };

    let mut batch: Vec<VectorPayloadInput> = Vec::new();
    for i in 0..50usize {
        batch.push(binary_input(i));
        batch.push(VectorPayloadInput {
            item_id: format!("chunk-{i}"),
            vector_index: 1,
            payload: VectorPayload::from_f32(&float_vec(i)),
            model_id: "minilm".to_string(),
            model_version: "1.0.0".to_string(),
            filed_at_ms: FILED_AT,
        });
    }
    store.add_payloads(&batch).expect("add_payloads");

    let bin = store.find_nearest(&engram(3), "minilm", 1).expect("find");
    assert_eq!(bin.first().map(|m| m.item_id.as_str()), Some("chunk-3"));

    let fl = store.find_nearest_float(&float_vec(3), "minilm", 3, FloatMetric::Cosine).expect("find float");
    assert!(!fl.is_empty());
    assert_eq!(fl.first().map(|m| m.item_id.as_str()), Some("chunk-3"));
}
