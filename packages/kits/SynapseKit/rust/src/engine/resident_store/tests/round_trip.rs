// codechi:test zit
//! Write, reopen, identical top-k.

use super::*;

// ── Round-trip: write → reopen → identical top-k ─────────────────────

#[test]
fn write_then_reopen_produces_identical_top_k() {
    let (_scratch, path) = tmp_path();
    let e1 = zero_engram();
    let e2 = Engram::new(1, 0, 0, 0);
    let e3 = Engram::new(0xFF, 0, 0, 0);
    let records = vec![
        (key("item-1"), e1),
        (key("item-2"), e2),
        (key("item-3"), e3),
    ];

    // Session 1: write.
    let mut store1 = ResidentArrayStore::new_binary(&path);
    for (k, e) in &records {
        store1.append(k.clone(), engram_bytes(e)).unwrap();
    }
    let snap1 = store1.snapshot();
    let mut idx1 = BruteForceIndex::new();
    let vecs: Vec<VectorPayload> = snap1.keys.iter().enumerate()
        .filter(|&(i, _)| !snap1.is_tombstoned(i))
        .map(|(i, _)| {
            let b = snap1.vector_bytes(i).to_vec();
            VectorPayload { kind: VectorKind::Binary, dim: 256, bytes: b, scale: None }
        }).collect();
    let ks: Vec<VectorRecordKey> = snap1.keys.iter().enumerate()
        .filter(|&(i, _)| !snap1.is_tombstoned(i))
        .map(|(_, k)| k.clone()).collect();
    idx1.build(&vecs, &ks).unwrap();
    let hits1 = idx1.search(
        &engram_payload(&zero_engram()),
        DenseMetric::HAMMING, 2, None
    ).unwrap();

    // Session 2: reopen via read_sidecar.
    let mut store2 = ResidentArrayStore::new_binary(&path);
    store2.load().unwrap();
    let snap2 = store2.snapshot();
    let mut idx2 = BruteForceIndex::new();
    let vecs2: Vec<VectorPayload> = snap2.keys.iter().enumerate()
        .filter(|&(i, _)| !snap2.is_tombstoned(i))
        .map(|(i, _)| {
            let b = snap2.vector_bytes(i).to_vec();
            VectorPayload { kind: VectorKind::Binary, dim: 256, bytes: b, scale: None }
        }).collect();
    let ks2: Vec<VectorRecordKey> = snap2.keys.iter().enumerate()
        .filter(|&(i, _)| !snap2.is_tombstoned(i))
        .map(|(_, k)| k.clone()).collect();
    idx2.build(&vecs2, &ks2).unwrap();
    let hits2 = idx2.search(
        &engram_payload(&zero_engram()),
        DenseMetric::HAMMING, 2, None
    ).unwrap();

    assert_eq!(hits1.len(), hits2.len());
    for (a, b) in hits1.iter().zip(hits2.iter()) {
        assert_eq!(a.key.item_id, b.key.item_id);
        assert_eq!(a.raw_distance, b.raw_distance);
    }
}
