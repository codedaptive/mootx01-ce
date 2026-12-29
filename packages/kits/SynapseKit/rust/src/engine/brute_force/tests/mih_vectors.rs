// codechi:test rit
//! The MIH spec vectors, run against the brute-force oracle.

use super::*;

// ── MIH spec vectors ──────────────────────────────────────────────────

#[test]
fn mih_vector1_exact_small_index_k2() {
    let mut idx = BruteForceIndex::new();
    idx.add(key("id-1"), engram_payload(&Engram::new(0, 0, 0, 0))).unwrap();
    idx.add(key("id-2"), engram_payload(&Engram::new(7, 0, 0, 0))).unwrap();
    idx.add(key("id-3"), engram_payload(&Engram::new(0xFF, 0, 0, 0))).unwrap();
    idx.add(key("id-4"), engram_payload(&Engram::new(0, 0, 0, 0x8000_0000_0000_0000))).unwrap();
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].key.item_id, "id-1");
    assert_eq!(hits[0].raw_distance, 0);
    assert_eq!(hits[1].key.item_id, "id-4");
    assert_eq!(hits[1].raw_distance, 1);
}

/// MIH-2 (SPEC B-6): id-4 and id-5 both sit at dist=1 with DIFFERENT
/// payloads; the smaller vec_hash (content hash) wins, not the item_id.
#[test]
fn mih_vector2_tie_break_by_vec_hash() {
    let mut idx = BruteForceIndex::new();
    let e4 = Engram::new(0, 0, 0, 0x8000_0000_0000_0000);
    let e5 = Engram::new(1, 0, 0, 0);
    idx.add(key("id-1"), engram_payload(&Engram::new(0, 0, 0, 0))).unwrap();
    idx.add(key("id-2"), engram_payload(&Engram::new(7, 0, 0, 0))).unwrap();
    idx.add(key("id-3"), engram_payload(&Engram::new(0xFF, 0, 0, 0))).unwrap();
    idx.add(key("id-4"), engram_payload(&e4)).unwrap();
    idx.add(key("id-5"), engram_payload(&e5)).unwrap();
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].key.item_id, "id-1"); assert_eq!(hits[0].raw_distance, 0);
    let winner = if super::super::super::fnv1a64(&e4.wire_bytes())
        < super::super::super::fnv1a64(&e5.wire_bytes()) { "id-4" } else { "id-5" };
    assert_eq!(hits[1].key.item_id, winner);
    assert_eq!(hits[1].raw_distance, 1);
}

/// SPEC B-6 residual: byte-identical payloads tie on distance AND
/// vec_hash — only then does item_id break the tie.
#[test]
fn mih_vector2b_identical_payloads_fall_to_item_id() {
    let mut idx = BruteForceIndex::new();
    let same = Engram::new(1, 0, 0, 0);
    idx.add(key("zzz"), engram_payload(&same)).unwrap();
    idx.add(key("aaa"), engram_payload(&same)).unwrap();
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 1, None).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].key.item_id, "aaa");
}

/// The two dist-4 survivors are the smallest by (vec_hash, item_id) (SPEC B-6).
#[test]
fn mih_vector3_multiband_three_way_tie() {
    let mut idx = BruteForceIndex::new();
    let candidates = [
        ("id-10", Engram::new(3, 3, 0, 0)),
        ("id-11", Engram::new(0, 0, 0, 0x0F)),
        ("id-12", Engram::new(0x0F, 0, 0, 0)),
    ];
    for (id, e) in &candidates {
        idx.add(key(id), engram_payload(e)).unwrap();
    }
    idx.add(key("id-13"), engram_payload(&Engram::new(1, 0, 0, 0))).unwrap();
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 3, None).unwrap();
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].key.item_id, "id-13"); assert_eq!(hits[0].raw_distance, 1);
    let mut ranked: Vec<(&str, u64)> = candidates.iter()
        .map(|(id, e)| (*id, super::super::super::fnv1a64(&e.wire_bytes())))
        .collect();
    ranked.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(b.0)));
    assert_eq!(hits[1].key.item_id, ranked[0].0); assert_eq!(hits[1].raw_distance, 4);
    assert_eq!(hits[2].key.item_id, ranked[1].0); assert_eq!(hits[2].raw_distance, 4);
}

#[test]
fn mih_vector4_fewer_than_k() {
    let mut idx = BruteForceIndex::new();
    idx.add(key("id-1"), engram_payload(&Engram::new(0, 0, 0, 0))).unwrap();
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 5, None).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].key.item_id, "id-1");
    assert_eq!(hits[0].raw_distance, 0);
}

#[test]
fn mih_vector5_delete_then_query() {
    let mut idx = BruteForceIndex::new();
    idx.add(key("id-1"), engram_payload(&Engram::new(0, 0, 0, 0))).unwrap();
    idx.add(key("id-2"), engram_payload(&Engram::new(7, 0, 0, 0))).unwrap();
    idx.add(key("id-3"), engram_payload(&Engram::new(0xFF, 0, 0, 0))).unwrap();
    idx.add(key("id-4"), engram_payload(&Engram::new(0, 0, 0, 0x8000_0000_0000_0000))).unwrap();
    idx.remove(&key("id-4")).unwrap();
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].key.item_id, "id-1"); assert_eq!(hits[0].raw_distance, 0);
    assert_eq!(hits[1].key.item_id, "id-2"); assert_eq!(hits[1].raw_distance, 3);
}
