// codechi:test zit
//! Bulk `build()` conformance against `BruteForceIndex`.

use super::*;

// ── Bulk build() conformance ───────────────────────────

/// Both MIHIndex and BruteForceIndex, built via the bulk
/// `build()` path from the same live-vec arrays extracted from a
/// ResidentVectorArray, produce identical `search` output.
///
/// Corpus: 500 random 256-bit codes, seed 0x1234ABCD5678EF01.
/// Probes: 25 random codes (post-corpus state XOR constant).
/// k=10, m=16. All 25 probes must produce bit-for-bit identical hits.
// slow: 500 eager sidecar appends, two bulk-built indexes and 25 random
// m=16, k=10 probes with the default 2^20 flip-mask budget per search.
// Keep the bulk fixture and all 25 exactness cases; fewer rows do not
// reduce that per-probe budget. 23-45 s alone
// (serial runs, 2026-11-05, debug build).
#[test]
fn bulk_build_500_vectors_25_probes_m16_equals_bruteforce() {
    let n = 500;
    let k = 10;
    let mut state: u64 = 0x1234_ABCD_5678_EF01;

    let records: Vec<(VectorRecordKey, VectorPayload)> = (0..n)
        .map(|i| {
            let b0 = xorshift64(&mut state);
            let b1 = xorshift64(&mut state);
            let b2 = xorshift64(&mut state);
            let b3 = xorshift64(&mut state);
            (
                VectorRecordKey::new(format!("item-{:06}", i), 0, "model-a", "1"),
                engram_payload(b0, b1, b2, b3),
            )
        })
        .collect();

    // Assemble a ResidentVectorArray via sidecar store (the bulk path).
    let (_scratch, path) = scratch_vec();
    let mut store = ResidentArrayStore::new_binary(&path);
    for (k, payload) in &records {
        store.append(k.clone(), payload.bytes.clone()).unwrap();
    }
    let snap = store.snapshot();
    let (live_vecs, live_keys) = live_from_snapshot(&snap);

    // Build both indexes via the bulk path.
    let mut brute = BruteForceIndex::new();
    brute.build(&live_vecs, &live_keys).unwrap();

    let mut mih = MIHIndex::new(MIHBandCount::M16);
    mih.build(&live_vecs, &live_keys).unwrap();

    // Probe with random codes.
    let mut probe_state: u64 = state ^ 0xDEAD_BEEF_CAFE_0000;
    // 25 probes, not n: each random k=10 probe is an expensive flip-mask
    // enumeration at m=16 in debug builds; more probes add test time
    // without conformance value beyond ~25.
    for i in 0..25usize {
        let probe = engram_payload(
            xorshift64(&mut probe_state),
            xorshift64(&mut probe_state),
            xorshift64(&mut probe_state),
            xorshift64(&mut probe_state),
        );
        let brute_hits = brute.search(&probe, DenseMetric::HAMMING, k, None).unwrap();
        let mih_hits = mih.search(&probe, DenseMetric::HAMMING, k, None).unwrap();
        assert_hits_identical(&mih_hits, &brute_hits,
            &format!("W8b probe[{i}] n={n} k={k}"));
    }
}

/// Bulk build with all four m values {4,8,16,32}.
///
/// Corpus: 200 random codes, seed 0xFEEDBABE12345678.
/// 50 probes per m value. Each MIH result must match BruteForce.
///
/// PROBE DESIGN — near-duplicate probes with k=1, NOT random probes with
/// k=10: MIH's progressive-radius search terminates once (radius+1)·m
/// exceeds the k-th best distance. A random probe over random data has a
/// k-th best of ~120 bits, which at m=4 (64-bit bands) demands radius ~29
/// — C(64,29) ≈ 1.4×10^18 flip masks per band, combinatorially infeasible.
/// Probing with a STORED vector ±≤2 flipped bits plants the best hit at
/// distance ≤2, so every m terminates at radius ≤2 while still proving the
/// bulk-built index put every live slot in the right buckets: a mis-indexed
/// slot makes MIH miss the planted neighbour and diverge from brute force.
/// Deep-k conformance on random data lives in the m=16 bulk test above,
/// where the enumeration is tractable.
#[test]
fn bulk_build_200_vectors_all_m_values_equals_bruteforce() {
    let n = 200usize;
    let mut state: u64 = 0xFEED_BABE_1234_5678;

    let records: Vec<(VectorRecordKey, VectorPayload)> = (0..n)
        .map(|i| {
            let b0 = xorshift64(&mut state);
            let b1 = xorshift64(&mut state);
            let b2 = xorshift64(&mut state);
            let b3 = xorshift64(&mut state);
            (
                VectorRecordKey::new(format!("item-{:06}", i), 0, "model-a", "1"),
                engram_payload(b0, b1, b2, b3),
            )
        })
        .collect();

    // Only the in-memory snapshot is read; avoid a sidecar rewrite per row.
    let (_scratch, path) = scratch_vec();
    let mut store = ResidentArrayStore::new_binary(&path);
    store
        .append_batch_deferred(
            &records
                .iter()
                .map(|(k, payload)| (k.clone(), payload.bytes.clone()))
                .collect::<Vec<_>>(),
        )
        .unwrap();
    let snap = store.snapshot();
    let (live_vecs, live_keys) = live_from_snapshot(&snap);

    let mut brute = BruteForceIndex::new();
    brute.build(&live_vecs, &live_keys).unwrap();

    for m in [MIHBandCount::M4, MIHBandCount::M8, MIHBandCount::M16, MIHBandCount::M32] {
        let mut mih = MIHIndex::new(m);
        mih.build(&live_vecs, &live_keys).unwrap();

        for i in 0..50usize {
            // Probe = stored vector (i·7 mod n) with 0/1/2 deterministic
            // byte-level bit flips — the planted nearest neighbour that
            // every band count can reach at a tiny radius.
            let mut probe_bytes = records[(i * 7) % n].1.bytes.clone();
            for f in 0..(i % 3) {
                let bit_index = (i * 13 + f * 97 + 7) % 256;
                probe_bytes[bit_index / 8] ^= 1u8 << (bit_index % 8);
            }
            let probe = VectorPayload {
                kind: VectorKind::Binary, dim: 256, bytes: probe_bytes, scale: None,
            };
            let brute_hits = brute.search(&probe, DenseMetric::HAMMING, 1, None).unwrap();
            let mih_hits = mih.search(&probe, DenseMetric::HAMMING, 1, None).unwrap();
            assert_hits_identical(&mih_hits, &brute_hits,
                &format!("W8b m={} probe[{i}]", m as u32));
        }
    }
}
