// codechi:test zit
//! The persistence round-trip through a real on-disk `.vec` sidecar.

use super::*;

// ── Persistence round-trip (real on-disk .vec sidecar) ───────────────────

#[test]
fn write_then_reopen_produces_identical_results() {
    let (_scratch, path) = scratch_vec();

    let records: &[(&str, u64)] = &[
        ("item-1", 0),
        ("item-2", 1),
        ("item-3", 3),
        ("item-4", 0xFF),
    ];

    // Session 1: write using new_binary (stride=32, binary lane).
    let mut store1 = ResidentArrayStore::new_binary(&path);
    for (id, b0) in records {
        store1.append(
            VectorRecordKey::new(*id, 0, "model-a", "1"),
            engram_payload(*b0, 0, 0, 0).bytes.clone(),
        ).unwrap();
    }
    let snap1 = store1.snapshot();
    let (vecs1, keys1) = live_from_snapshot(&snap1);
    let mut mih1 = MIHIndex::new(MIHBandCount::M4);
    mih1.build(&vecs1, &keys1).unwrap();
    let hits_before = mih1.search(&zero_payload(), DenseMetric::HAMMING, 3, None).unwrap();

    // Session 2: reopen from on-disk sidecar.
    let mut store2 = ResidentArrayStore::new_binary(&path);
    store2.load().unwrap();
    let snap2 = store2.snapshot();
    let (vecs2, keys2) = live_from_snapshot(&snap2);
    let mut mih2 = MIHIndex::new(MIHBandCount::M4);
    mih2.build(&vecs2, &keys2).unwrap();
    let hits_after = mih2.search(&zero_payload(), DenseMetric::HAMMING, 3, None).unwrap();

    assert_hits_identical(&hits_before, &hits_after, "persistence-reopen");
}

#[test]
fn persistence_reopen_equals_brute_force() {
    // Uses near data so stopping rule fires quickly with m=8 (sub_bits=32).
    let (_scratch, path) = scratch_vec();

    let mut state: u64 = 0xCAFEBABEDEADBEEF;
    let probe_b0 = xorshift64(&mut state);
    let probe_b1 = xorshift64(&mut state);
    let probe_b2 = xorshift64(&mut state);
    let probe_b3 = xorshift64(&mut state);
    let probe = engram_payload(probe_b0, probe_b1, probe_b2, probe_b3);

    let n = 40_usize;
    let k = 10_usize;
    // Generate k near records (within 1 bit of probe.block0).
    let mut records: Vec<(VectorRecordKey, VectorPayload)> = Vec::new();
    for i in 0..k {
        let flip = 1u64 << (xorshift64(&mut state) % 8);
        let b0 = probe_b0 ^ flip;
        records.push((
            VectorRecordKey::new(&format!("near-{:06}", i), 0, "model-a", "1"),
            engram_payload(b0, probe_b1, probe_b2, probe_b3),
        ));
    }
    // Generate n-k random far records.
    for i in k..n {
        let b0 = xorshift64(&mut state);
        let b1 = xorshift64(&mut state);
        let b2 = xorshift64(&mut state);
        let b3 = xorshift64(&mut state);
        records.push((
            VectorRecordKey::new(&format!("rand-{:06}", i), 0, "model-a", "1"),
            engram_payload(b0, b1, b2, b3),
        ));
    }

    // Write sidecar.
    let mut store = ResidentArrayStore::new_binary(&path);
    for (k, payload) in &records {
        store.append(k.clone(), payload.bytes.clone()).unwrap();
    }

    // Ground truth: BruteForce from add() calls.
    let mut brute = BruteForceIndex::new();
    for (k, payload) in &records {
        brute.add(k.clone(), payload.clone()).unwrap();
    }
    let brute_hits = brute.search(&probe, DenseMetric::HAMMING, k, None).unwrap();

    // Reopen and build MIH from sidecar.
    let mut store2 = ResidentArrayStore::new_binary(&path);
    store2.load().unwrap();
    let snap = store2.snapshot();
    let (live_vecs, live_keys) = live_from_snapshot(&snap);
    let mut mih = MIHIndex::new(MIHBandCount::M8);
    mih.build(&live_vecs, &live_keys).unwrap();
    let mih_hits = mih.search(&probe, DenseMetric::HAMMING, k, None).unwrap();

    assert_hits_identical(&mih_hits, &brute_hits, "persistence-vs-brute");
}
