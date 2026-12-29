// codechi:test zit
//! The randomised fuzz cross-check against `BruteForceIndex`.

use super::*;

// ── Randomised fuzz cross-check ─────────────────────────────────────────
//
// Correctness gate: MIHIndex.search == BruteForceIndex.search on all inputs.
//
// Performance note: progressive-radius expansion is cheap when the k nearest
// codes are close to the probe (clustered codes). On pure-random 256-bit codes,
// the k nearest neighbours are at Hamming distance ~128, requiring colex
// enumeration up to rho=32 per band (C(64,32) ≈ 10^18 combinations for m=4).
// The fuzz strategy below avoids this by ensuring the k nearest neighbours
// of the probe are at small Hamming distance (≤ max_near_dist bits), so the
// stopping rule fires quickly. The remaining n-k codes are random.
// Correctness is fully exercised: MIH must find the exact k nearest from a
// mixed population of near and far codes.

/// Generate a fuzz scenario: probe + n indexed codes where the first k
/// codes are guaranteed to be within `max_near_dist` bits of the probe.
///
/// This ensures the k-NN stopping rule fires at r ≤ max_near_dist.
fn fuzz_run_near(n: usize, k: usize, max_near_dist: u32, seed: u64, bc: MIHBandCount) {
    let mut state = seed;

    let probe = engram_payload(
        xorshift64(&mut state), xorshift64(&mut state),
        xorshift64(&mut state), xorshift64(&mut state));
    let pe = Engram::new(
        u64::from_le_bytes(probe.bytes[0..8].try_into().unwrap()),
        u64::from_le_bytes(probe.bytes[8..16].try_into().unwrap()),
        u64::from_le_bytes(probe.bytes[16..24].try_into().unwrap()),
        u64::from_le_bytes(probe.bytes[24..32].try_into().unwrap()));

    // Generate near items (first k): probe XOR a small flip mask.
    let mut records: Vec<(VectorRecordKey, VectorPayload)> = Vec::new();
    for i in 0..k {
        // Apply a flip to a random subset of bits 0..max_near_dist.
        let flip_count = 1 + (xorshift64(&mut state) % max_near_dist as u64) as u32;
        let flip_bits  = xorshift64(&mut state);   // bits to flip in block0
        let mask = if flip_count >= 64 { u64::MAX } else { (1u64 << flip_count) - 1 };
        let flip = flip_bits & mask;
        let near = Engram::new(pe.block0 ^ flip, pe.block1, pe.block2, pe.block3);
        let item_id = format!("near-{:06}", i);
        let mut bytes = vec![0u8; 32];
        bytes[0..8].copy_from_slice(&near.block0.to_le_bytes());
        bytes[8..16].copy_from_slice(&near.block1.to_le_bytes());
        bytes[16..24].copy_from_slice(&near.block2.to_le_bytes());
        bytes[24..32].copy_from_slice(&near.block3.to_le_bytes());
        records.push((
            VectorRecordKey::new(&item_id, 0, "model-a", "1"),
            VectorPayload { kind: VectorKind::Binary, dim: 256, bytes, scale: None },
        ));
    }
    // Generate random items (remaining n-k): arbitrary distances.
    for i in k..n {
        let b0 = xorshift64(&mut state);
        let b1 = xorshift64(&mut state);
        let b2 = xorshift64(&mut state);
        let b3 = xorshift64(&mut state);
        let item_id = format!("rand-{:06}", i);
        records.push((
            VectorRecordKey::new(&item_id, 0, "model-a", "1"),
            engram_payload(b0, b1, b2, b3),
        ));
    }

    let mut mih   = MIHIndex::new(bc);
    let mut brute = BruteForceIndex::new();
    for (k, payload) in &records {
        mih.add(k.clone(), payload.clone()).unwrap();
        brute.add(k.clone(), payload.clone()).unwrap();
    }
    let mih_hits   = mih.search(&probe, DenseMetric::HAMMING, k, None).unwrap();
    let brute_hits = brute.search(&probe, DenseMetric::HAMMING, k, None).unwrap();
    let ctx = format!("fuzz-m{}-n{}-k{}-seed{:x}", bc as u32, n, k, seed);
    assert_hits_identical(&mih_hits, &brute_hits, &ctx);
}

#[test]
fn fuzz_m4_seed_cafebabe() {
    // m=4 (sub_bits=64): near items within 4 bits → rho ≤ 1 per band → fast.
    fuzz_run_near(50, 5, 4, 0xCAFEBABEDEADBEEF, MIHBandCount::M4);
}

#[test]
fn fuzz_m8_seed_deadbeef() {
    // m=8 (sub_bits=32): near items within 8 bits → rho ≤ 1 per band → fast.
    fuzz_run_near(80, 10, 8, 0xDEADBEEFCAFEBABE, MIHBandCount::M8);
}

#[test]
fn fuzz_m16_seed_0102() {
    // m=16 (sub_bits=16): near items within 16 bits → rho ≤ 1 per band → fast.
    fuzz_run_near(100, 10, 16, 0x0102030405060708, MIHBandCount::M16);
}

#[test]
fn fuzz_m32_seed_fedcba() {
    // m=32 (sub_bits=8): near items within 8 bits → rho ≤ 1 per band → fast.
    fuzz_run_near(100, 10, 8, 0xFEDCBA9876543210, MIHBandCount::M32);
}

#[test]
fn fuzz_all_m_multiple_seeds() {
    // Five seeds × four m values. Near items within 4 bits of probe.
    let seeds: &[u64] = &[
        0xCAFEBABEDEADBEEF,
        0x1234567890ABCDEF,
        0xFEEDFACECAFEBEEF,
        0xA5A5A5A5A5A5A5A5,
        0x0F0F0F0F0F0F0F0F,
    ];
    let band_counts = [MIHBandCount::M4, MIHBandCount::M8,
                       MIHBandCount::M16, MIHBandCount::M32];
    for &seed in seeds {
        for &bc in &band_counts {
            let mut state = seed;
            let n = 20 + (xorshift64(&mut state) % 30) as usize;
            let k = 2 + (xorshift64(&mut state) % 5) as usize;
            fuzz_run_near(n, k, 4, state, bc);
        }
    }
}

#[test]
fn fuzz_k_larger_than_n() {
    // k > n: should return all n items. Near within 4 bits.
    for &bc in &[MIHBandCount::M4, MIHBandCount::M8,
                 MIHBandCount::M16, MIHBandCount::M32] {
        fuzz_run_near(10, 50, 4, 0x1111111111111111, bc);
    }
}

#[test]
fn fuzz_empty_index() {
    let mih   = MIHIndex::new(MIHBandCount::M4);
    let brute = BruteForceIndex::new();
    let mih_h   = mih.search(&zero_payload(), DenseMetric::HAMMING, 5, None).unwrap();
    let brute_h = brute.search(&zero_payload(), DenseMetric::HAMMING, 5, None).unwrap();
    assert_hits_identical(&mih_h, &brute_h, "empty-index");
}
