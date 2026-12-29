// codechi:test zit
//! The conformance gate on the hamming_nn_topk_tie vector.

use super::*;

// ── Conformance gate ───────────────────────────────────────────────────
//
// Uses the codes of the hamming_nn_topk_tie.json vector: 5 candidates all at
// Hamming distance 1 from the zero anchor. The expected result is
// deliberately NOT that vector's (HammingNN breaks the tie by row ID;
// recall follows SPEC B-6). Top-3 must be the three
// with the smallest vec_hash (FNV-1a content hash, SPEC B-6);
// item_id is only the final backstop — derived below, not assumed.

#[test]
fn conformance_gate_hamming_nn_topk_tie() {
    let anchor = zero_engram();
    // Same codes as hamming_nn_topk_tie.json.
    // row_id=1 → block0=1,  row_id=2 → block0=2, row_id=3 → block0=8,
    // row_id=4 → block0=4,  row_id=5 → block0=16
    let candidates: Vec<(&str, Engram)> = vec![
        ("00000000-0000-0000-0000-000000000005", Engram::new(16, 0, 0, 0)),
        ("00000000-0000-0000-0000-000000000003", Engram::new(8,  0, 0, 0)),
        ("00000000-0000-0000-0000-000000000001", Engram::new(1,  0, 0, 0)),
        ("00000000-0000-0000-0000-000000000004", Engram::new(4,  0, 0, 0)),
        ("00000000-0000-0000-0000-000000000002", Engram::new(2,  0, 0, 0)),
    ];
    let mut idx = BruteForceIndex::new();
    for (item_id, e) in &candidates {
        idx.add(key(item_id), engram_payload(e)).unwrap();
    }
    let hits = idx.search(
        &engram_payload(&anchor),
        DenseMetric::HAMMING,
        3,
        None,
    ).unwrap();
    assert_eq!(hits.len(), 3);
    for h in &hits { assert_eq!(h.raw_distance, 1); }
    // Tie-break: vec_hash ASC (the candidates carry DISTINCT payloads),
    // item_id only as the final backstop — derive the expected winners
    // from the hashes exactly as the engine does.
    let mut ranked: Vec<(&str, u64)> = candidates.iter()
        .map(|(id, e)| (*id, super::super::super::fnv1a64(&e.wire_bytes())))
        .collect();
    ranked.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(b.0)));
    assert_eq!(hits[0].key.item_id, ranked[0].0);
    assert_eq!(hits[1].key.item_id, ranked[1].0);
    assert_eq!(hits[2].key.item_id, ranked[2].0);
}
