// codechi:test zit
//! One item_id with distinct vector_index values, and full-key upserts.

use super::*;

// ── Same item_id, distinct vector_index ─────────────────────────────────

/// Two binary vectors that share the same item_id but differ in vector_index
/// must BOTH survive in the index and BOTH be retrievable independently.
///
/// The identity is the full VectorRecordKey (item_id, vector_index, model_id,
/// model_version), so both slots coexist.
#[test]
fn same_item_id_distinct_vector_index_both_survive() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);

    // Two vectors under the same item_id but different vector_index (ColBERT-style).
    let key0 = VectorRecordKey::new("item-A", 0, "model-a", "1");
    let key1 = VectorRecordKey::new("item-A", 1, "model-a", "1");

    // vec0 = all-zeros (Hamming dist 0 to zero-probe)
    // vec1 = 1 bit set  (Hamming dist 1 to zero-probe)
    mih.add(key0.clone(), engram_payload(0, 0, 0, 0)).unwrap();
    mih.add(key1.clone(), engram_payload(1, 0, 0, 0)).unwrap();

    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 4, None).unwrap();

    // Both entries must appear.
    assert_eq!(hits.len(), 2, "both same-item_id slots must survive in the index");
    // vec0 is closer; vec1 one bit further.
    assert_eq!(hits[0].key, key0, "closest hit must be the zero-distance slot");
    assert_eq!(hits[0].raw_distance, 0);
    assert_eq!(hits[1].key, key1, "second hit must be the one-bit-set slot");
    assert_eq!(hits[1].raw_distance, 1);
}

/// Same item_id through the `build()` (bulk) path. Verifies that both the
/// `add` and `build` paths keep both entries.
#[test]
fn same_item_id_via_build_both_survive() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    let mut brute = BruteForceIndex::new();

    let key0 = VectorRecordKey::new("shared", 0, "model-a", "1");
    let key1 = VectorRecordKey::new("shared", 1, "model-a", "1");
    let key2 = VectorRecordKey::new("other",  0, "model-a", "1");

    let payloads = vec![
        engram_payload(0, 0, 0, 0),  // key0 — dist 0
        engram_payload(3, 0, 0, 0),  // key1 — dist 2
        engram_payload(0xFF, 0, 0, 0), // key2 — dist 8
    ];
    let keys = vec![key0.clone(), key1.clone(), key2.clone()];

    mih.build(&payloads, &keys).unwrap();
    brute.build(&payloads, &keys).unwrap();

    let probe = zero_payload();
    let mih_hits   = mih.search(&probe, DenseMetric::HAMMING, 3, None).unwrap();
    let brute_hits = brute.search(&probe, DenseMetric::HAMMING, 3, None).unwrap();

    assert_eq!(mih_hits.len(), 3, "all three slots (two sharing item_id) must be present");
    assert_hits_identical(&mih_hits, &brute_hits, "same_item_id_via_build");
}

/// Upsert on the SAME full VectorRecordKey (not just same item_id) must replace.
/// This verifies the upsert contract is preserved: identical keys get replaced,
/// co-item-id siblings do NOT.
#[test]
fn upsert_same_full_key_replaces_not_sibling() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);

    let key0 = VectorRecordKey::new("item-A", 0, "model-a", "1");
    let key1 = VectorRecordKey::new("item-A", 1, "model-a", "1");

    // Both start as all-zeros.
    mih.add(key0.clone(), engram_payload(0, 0, 0, 0)).unwrap();
    mih.add(key1.clone(), engram_payload(0, 0, 0, 0)).unwrap();

    // Upsert key0 with a different vector (1 bit set).
    mih.add(key0.clone(), engram_payload(1, 0, 0, 0)).unwrap();

    // Now key0 has dist=1 and key1 has dist=0.
    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 4, None).unwrap();
    assert_eq!(hits.len(), 2, "there must still be exactly two entries");
    assert_eq!(hits[0].key, key1, "key1 unchanged (dist=0) must rank first");
    assert_eq!(hits[0].raw_distance, 0);
    assert_eq!(hits[1].key, key0, "key0 (upserted, dist=1) must rank second");
    assert_eq!(hits[1].raw_distance, 1);
}
