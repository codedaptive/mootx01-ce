// codechi:test rit
//! The canonical spec vectors (§1.10).

use super::*;

// ── Canonical spec vectors (§1.10) ───────────────────────────────────────

#[test]
fn mih1_exact_small_index_k2() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    mih.add(key("id-1"), engram_payload(0, 0, 0, 0)).unwrap();
    mih.add(key("id-2"), engram_payload(7, 0, 0, 0)).unwrap();
    mih.add(key("id-3"), engram_payload(0xFF, 0, 0, 0)).unwrap();
    mih.add(key("id-4"), engram_payload(0, 0, 0, 0x8000_0000_0000_0000)).unwrap();

    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].key.item_id, "id-1");
    assert_eq!(hits[0].raw_distance, 0);
    assert_eq!(hits[1].key.item_id, "id-4");
    assert_eq!(hits[1].raw_distance, 1);
}

/// MIH-2 (SPEC B-6): the smaller vec_hash (content hash) wins the
/// boundary tie among distinct payloads, not the item_id.
#[test]
fn mih2_tie_break_by_vec_hash() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    mih.add(key("id-1"), engram_payload(0, 0, 0, 0)).unwrap();
    mih.add(key("id-2"), engram_payload(7, 0, 0, 0)).unwrap();
    mih.add(key("id-3"), engram_payload(0xFF, 0, 0, 0)).unwrap();
    mih.add(key("id-4"), engram_payload(0, 0, 0, 0x8000_0000_0000_0000)).unwrap();
    mih.add(key("id-5"), engram_payload(1, 0, 0, 0)).unwrap();

    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].key.item_id, "id-1"); assert_eq!(hits[0].raw_distance, 0);
    let h4 = super::super::super::fnv1a64(&Engram::new(0, 0, 0, 0x8000_0000_0000_0000).wire_bytes());
    let h5 = super::super::super::fnv1a64(&Engram::new(1, 0, 0, 0).wire_bytes());
    let winner = if h4 < h5 { "id-4" } else { "id-5" };
    assert_eq!(hits[1].key.item_id, winner);
    assert_eq!(hits[1].raw_distance, 1);
}

/// SPEC B-6 residual: byte-identical payloads fall to item_id.
#[test]
fn mih2b_identical_payloads_fall_to_item_id() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    mih.add(key("zzz"), engram_payload(1, 0, 0, 0)).unwrap();
    mih.add(key("aaa"), engram_payload(1, 0, 0, 0)).unwrap();
    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 1, None).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].key.item_id, "aaa");
}

/// The two dist-4 survivors are the smallest by (vec_hash, item_id) (SPEC B-6).
#[test]
fn mih3_multiband_three_way_tie_k3() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    let candidates: [(&str, (u64, u64, u64, u64)); 3] = [
        ("id-10", (3, 3, 0, 0)),
        ("id-11", (0, 0, 0, 0x0F)),
        ("id-12", (0x0F, 0, 0, 0)),
    ];
    for (id, (b0, b1, b2, b3)) in &candidates {
        mih.add(key(id), engram_payload(*b0, *b1, *b2, *b3)).unwrap();
    }
    mih.add(key("id-13"), engram_payload(1, 0, 0, 0)).unwrap();

    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 3, None).unwrap();
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].key.item_id, "id-13"); assert_eq!(hits[0].raw_distance, 1);
    let mut ranked: Vec<(&str, u64)> = candidates.iter()
        .map(|(id, (b0, b1, b2, b3))| {
            let e = Engram::new(*b0, *b1, *b2, *b3);
            (*id, super::super::super::fnv1a64(&e.wire_bytes()))
        })
        .collect();
    ranked.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(b.0)));
    assert_eq!(hits[1].key.item_id, ranked[0].0); assert_eq!(hits[1].raw_distance, 4);
    assert_eq!(hits[2].key.item_id, ranked[1].0); assert_eq!(hits[2].raw_distance, 4);
}

#[test]
fn mih4_fewer_than_k() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    mih.add(key("id-1"), engram_payload(0, 0, 0, 0)).unwrap();
    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 5, None).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].key.item_id, "id-1");
    assert_eq!(hits[0].raw_distance, 0);
}

#[test]
fn mih5_delete_then_query() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    mih.add(key("id-1"), engram_payload(0, 0, 0, 0)).unwrap();
    mih.add(key("id-2"), engram_payload(7, 0, 0, 0)).unwrap();
    mih.add(key("id-3"), engram_payload(0xFF, 0, 0, 0)).unwrap();
    mih.add(key("id-4"), engram_payload(0, 0, 0, 0x8000_0000_0000_0000)).unwrap();
    mih.remove(&key("id-4")).unwrap();

    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].key.item_id, "id-1"); assert_eq!(hits[0].raw_distance, 0);
    assert_eq!(hits[1].key.item_id, "id-2"); assert_eq!(hits[1].raw_distance, 3);
}
