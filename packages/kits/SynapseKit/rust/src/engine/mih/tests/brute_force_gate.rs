// codechi:test zit
//! MIH == BruteForce on the canonical vectors.

use super::*;

// ── MIH == BruteForce gate on canonical vectors ─────────────────────────

fn gate_test(records: &[(&str, u64, u64, u64, u64)], k: usize, bc: MIHBandCount) {
    let mut mih   = MIHIndex::new(bc);
    let mut brute = BruteForceIndex::new();
    for (id, b0, b1, b2, b3) in records {
        let p = engram_payload(*b0, *b1, *b2, *b3);
        mih.add(key(id), p.clone()).unwrap();
        brute.add(key(id), p).unwrap();
    }
    let mih_hits   = mih.search(&zero_payload(), DenseMetric::HAMMING, k, None).unwrap();
    let brute_hits = brute.search(&zero_payload(), DenseMetric::HAMMING, k, None).unwrap();
    let ctx = format!("gate-m{}-k{}", bc as u32, k);
    assert_hits_identical(&mih_hits, &brute_hits, &ctx);
}

#[test]
fn gate_mih1_m4() {
    gate_test(&[
        ("id-1", 0, 0, 0, 0),
        ("id-2", 7, 0, 0, 0),
        ("id-3", 0xFF, 0, 0, 0),
        ("id-4", 0, 0, 0, 0x8000_0000_0000_0000),
    ], 2, MIHBandCount::M4);
}

#[test]
fn gate_mih2_m4() {
    gate_test(&[
        ("id-1", 0, 0, 0, 0),
        ("id-2", 7, 0, 0, 0),
        ("id-3", 0xFF, 0, 0, 0),
        ("id-4", 0, 0, 0, 0x8000_0000_0000_0000),
        ("id-5", 1, 0, 0, 0),
    ], 2, MIHBandCount::M4);
}

#[test]
fn gate_mih3_m4() {
    gate_test(&[
        ("id-10", 3, 3, 0, 0),
        ("id-11", 0, 0, 0, 0x0F),
        ("id-12", 0x0F, 0, 0, 0),
        ("id-13", 1, 0, 0, 0),
    ], 3, MIHBandCount::M4);
}

#[test]
fn gate_mih4_m4() {
    gate_test(&[("id-1", 0, 0, 0, 0)], 5, MIHBandCount::M4);
}

#[test]
fn gate_mih5_delete() {
    let records: &[(&str, u64, u64, u64, u64)] = &[
        ("id-1", 0, 0, 0, 0),
        ("id-2", 7, 0, 0, 0),
        ("id-3", 0xFF, 0, 0, 0),
        ("id-4", 0, 0, 0, 0x8000_0000_0000_0000),
    ];
    let mut mih   = MIHIndex::new(MIHBandCount::M4);
    let mut brute = BruteForceIndex::new();
    for (id, b0, b1, b2, b3) in records {
        let p = engram_payload(*b0, *b1, *b2, *b3);
        mih.add(key(id), p.clone()).unwrap();
        brute.add(key(id), p).unwrap();
    }
    mih.remove(&key("id-4")).unwrap();
    brute.remove(&key("id-4")).unwrap();
    let mih_hits   = mih.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
    let brute_hits = brute.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
    assert_hits_identical(&mih_hits, &brute_hits, "gate-mih5-delete");
}
