// codechi:test zit
//! The enumeration-budget guard: deep-k random probes and the forced fallback.

use super::*;

// ── Enumeration-budget guard — deep-k random probes ─────────────────────

/// n=300, m=4, k=10. All probes are uniformly random (no planted near items).
/// Without the enumeration-budget guard this shape hangs for hours; with it,
/// the engine falls back to brute scan and returns exact results matching BruteForce.
// slow: n=300, m=4 and 10 asserted random probes; ~3.0-5.5 s alone (serial runs, 2026-11-05, debug build).
#[test]
fn deep_k_random_m4_n300_equals_bruteforce() {
    let n = 300usize;
    let k = 10usize;
    let mut state: u64 = 0x1A2B3C4D5E6F0011;

    // Build corpus — purely random 256-bit codes, no planted near items.
    let mut records: Vec<(VectorRecordKey, VectorPayload)> = Vec::new();
    for i in 0..n {
        let b0 = xorshift64(&mut state);
        let b1 = xorshift64(&mut state);
        let b2 = xorshift64(&mut state);
        let b3 = xorshift64(&mut state);
        records.push((
            VectorRecordKey::new(format!("item-{:06}", i), 0, "model-a", "1"),
            engram_payload(b0, b1, b2, b3),
        ));
    }

    let mut mih   = MIHIndex::new(MIHBandCount::M4);
    let mut brute = BruteForceIndex::new();
    for (k_, payload) in &records {
        mih.add(k_.clone(), payload.clone()).unwrap();
        brute.add(k_.clone(), payload.clone()).unwrap();
    }

    // 10 random probes; without the guard each would hang for hours at m=4.
    for i in 0..10usize {
        let probe = engram_payload(
            xorshift64(&mut state),
            xorshift64(&mut state),
            xorshift64(&mut state),
            xorshift64(&mut state),
        );
        let mih_hits   = mih.search(&probe, DenseMetric::HAMMING, k, None).unwrap();
        let brute_hits = brute.search(&probe, DenseMetric::HAMMING, k, None).unwrap();
        assert_hits_identical(&mih_hits, &brute_hits,
            &format!("deepK-random-m4-n300 probe[{i}]"));
    }
}

/// Forced fallback: mask_budget=1 causes brute_scan on every non-trivial query.
/// This is the unit test for the brute_scan code path: even with an impossibly
/// tight budget the output must be identical to BruteForce.
#[test]
fn forced_fallback_equals_bruteforce() {
    // mask_budget=1 means the projection for rho=0 (m*1=4) > 1,
    // so fallback fires immediately for any non-trivial probe distance.
    let mut mih   = MIHIndex::new_with_budget(MIHBandCount::M4, Some(1));
    let mut brute = BruteForceIndex::new();

    let mut state: u64 = 0xFEDCBA9876543210;
    let n = 50usize;
    for i in 0..n {
        let b0 = xorshift64(&mut state);
        let b1 = xorshift64(&mut state);
        let b2 = xorshift64(&mut state);
        let b3 = xorshift64(&mut state);
        let p = engram_payload(b0, b1, b2, b3);
        let k_ = VectorRecordKey::new(format!("item-{:04}", i), 0, "model-a", "1");
        mih.add(k_.clone(), p.clone()).unwrap();
        brute.add(k_.clone(), p).unwrap();
    }

    for i in 0..5usize {
        let probe = engram_payload(
            xorshift64(&mut state),
            xorshift64(&mut state),
            xorshift64(&mut state),
            xorshift64(&mut state),
        );
        let mih_hits   = mih.search(&probe, DenseMetric::HAMMING, 10, None).unwrap();
        let brute_hits = brute.search(&probe, DenseMetric::HAMMING, 10, None).unwrap();
        assert_hits_identical(&mih_hits, &brute_hits,
            &format!("forced-fallback probe[{i}]"));
    }
}
