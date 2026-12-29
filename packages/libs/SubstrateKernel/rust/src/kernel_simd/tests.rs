use super::*;
use crate::kernel::{ScalarKernel, SubstrateKernel};

fn fingerprints(seed: u64, count: usize) -> Vec<Fingerprint256> {
    let mut state = seed.wrapping_add(0x9E3779B97F4A7C15);
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    (0..count)
        .map(|_| Fingerprint256::new(next(), next(), next(), next()))
        .collect()
}

#[test]
fn simd_count_fold_matches_scalar_across_sizes() {
    // The SIMD vertical counter must equal the scalar reference at
    // every size. The list includes 2^k-1, 2^k and 2^k+1 around the
    // powers of two where the number of counter planes grows.
    let scalar = ScalarKernel::new();
    let simd = SimdKernel::new();
    for n in [1usize, 2, 3, 4, 7, 8, 15, 16, 31, 255, 256, 257, 1000, 4096] {
        let fps = fingerprints((n as u64).wrapping_mul(0x100000001B3), n);
        let reference = scalar.count_fold_256(&fps);
        let got = simd.count_fold_256(&fps);
        assert_eq!(got, reference, "SIMD diverged from scalar at n={}", n);
        assert_eq!(got.n(), n as u32);
    }
}

#[test]
fn simd_count_fold_empty() {
    assert_eq!(SimdKernel::new().count_fold_256(&[]), CountVector256::zero());
}

// ----- PackedFamily rejects short plane masks before indexing
//
// PackedFamily::new takes the word count from plane 0 and must reject any
// plane whose positive or negative mask differs from that count, with a
// message naming the plane, the mask and both lengths. Without the check
// the packing loop indexes past the end of the short mask and panics with
// a bare index-out-of-bounds message.
//
// The public route into PackedFamily::new is simhash_block_batch.
// simhash_block delegates to the scalar reference and never packs a family.

/// A valid 64-plane family whose planes each carry 4-word masks
/// (input_bit_length 256).
fn packed_test_family_256() -> HyperplaneFamily {
    HyperplaneFamily::generate(&[0x5Au8; 32], 0, 256, 1.0)
}

#[test]
#[should_panic(expected = "PackedFamily: plane 5 positive_mask has 3 words, expected 4")]
fn packed_family_rejects_short_positive_mask() {
    let mut family = packed_test_family_256();
    family.planes[5].positive_mask.truncate(3);
    let input = [0u64; 4];
    let mut out = [0u64; 1];
    SimdKernel::new().simhash_block_batch(&[&input[..]], &family, &mut out);
}

#[test]
#[should_panic(expected = "PackedFamily: plane 63 negative_mask has 3 words, expected 4")]
fn packed_family_rejects_short_negative_mask() {
    let mut family = packed_test_family_256();
    family.planes[63].negative_mask.truncate(3);
    let input = [0u64; 4];
    let mut out = [0u64; 1];
    SimdKernel::new().simhash_block_batch(&[&input[..]], &family, &mut out);
}

// ----- SimdKernel equals ScalarKernel on top-K and batched SimHash
//
// Top-K and batched SimHash have no other in-crate comparison with the
// scalar reference. These tests close that gap. Inputs come from the
// seeded `fingerprints` helper above, so every run uses the same data.

#[test]
fn simd_hamming_top_k_matches_scalar_across_n_and_k() {
    let scalar = ScalarKernel::new();
    let simd = SimdKernel::new();
    for (n_idx, n) in [0usize, 1, 7, 64, 1000].into_iter().enumerate() {
        let candidates = fingerprints(0xC700_0000 + n_idx as u64, n);
        let probe = fingerprints(0xC7AA_0000 + n_idx as u64, 1)[0];
        for k in [0usize, 1, 5, n, n + 3] {
            let want = scalar.hamming_top_k(&probe, &candidates, k);
            let got = simd.hamming_top_k(&probe, &candidates, k);
            assert_eq!(got, want,
                       "SimdKernel::hamming_top_k diverged from ScalarKernel at n={}, k={}",
                       n, k);
            assert_eq!(got.len(), k.min(n),
                       "hamming_top_k must return min(k, n) entries at n={}, k={}", n, k);
        }
    }
}

#[test]
fn simd_hamming_top_k_ties_break_by_index_ascending() {
    let scalar = ScalarKernel::new();
    let simd = SimdKernel::new();
    let probe = Fingerprint256::ZERO;
    // Duplicated fingerprints give equal distances at several indices.
    //   idx: 0  1  2  3  4  5  6  7  8  9
    //   d:   3  1  3  1  8  1  3  1  8  3
    let a = Fingerprint256::new(0b0111, 0, 0, 0);          // distance 3
    let b = Fingerprint256::new(0b0001, 0, 0, 0);          // distance 1
    let c = Fingerprint256::new(0b1111_1111, 0, 0, 0);     // distance 8
    let candidates = [a, b, a, b, c, b, a, b, c, a];

    // Equal distances must come back in ascending index order.
    let expected_k6 = vec![(1usize, 1u32), (3, 1), (5, 1), (7, 1), (0, 3), (2, 3)];
    let expected_k10 = vec![(1usize, 1u32), (3, 1), (5, 1), (7, 1), (0, 3), (2, 3),
                            (6, 3), (9, 3), (4, 8), (8, 8)];
    assert_eq!(scalar.hamming_top_k(&probe, &candidates, 6), expected_k6,
               "ScalarKernel tie order at k=6");
    assert_eq!(simd.hamming_top_k(&probe, &candidates, 6), expected_k6,
               "SimdKernel tie order at k=6");
    assert_eq!(scalar.hamming_top_k(&probe, &candidates, 10), expected_k10,
               "ScalarKernel tie order at k=10");
    assert_eq!(simd.hamming_top_k(&probe, &candidates, 10), expected_k10,
               "SimdKernel tie order at k=10");

    // Every candidate identical: the top-3 must be the first three indices.
    let same = vec![a; 5];
    let expected_same = vec![(0usize, 3u32), (1, 3), (2, 3)];
    assert_eq!(scalar.hamming_top_k(&probe, &same, 3), expected_same,
               "ScalarKernel must keep the lowest indices among identical candidates");
    assert_eq!(simd.hamming_top_k(&probe, &same, 3), expected_same,
               "SimdKernel must keep the lowest indices among identical candidates");
}

#[test]
fn simd_simhash_block_batch_matches_scalar_across_batch_sizes() {
    let scalar = ScalarKernel::new();
    let simd = SimdKernel::new();
    // density 1.0: every bit is active. density 0.5: sparse planes with
    // zero bits in the masks, which the packed layout must also handle.
    for density in [1.0f64, 0.5] {
        let family = HyperplaneFamily::generate(&[0x17u8; 32], 0, 256, density);
        for batch in [0usize, 1, 2, 7, 64, 257] {
            let owned: Vec<[u64; 4]> = fingerprints(0xC7B0_0000 + batch as u64, batch)
                .iter()
                .map(|f| [f.block0, f.block1, f.block2, f.block3])
                .collect();
            let inputs: Vec<&[u64]> = owned.iter().map(|w| &w[..]).collect();
            let mut want = vec![0u64; batch];
            let mut got = vec![0u64; batch];
            scalar.simhash_block_batch(&inputs, &family, &mut want);
            simd.simhash_block_batch(&inputs, &family, &mut got);
            assert_eq!(got, want,
                       "SimdKernel::simhash_block_batch diverged from ScalarKernel \
                        at batch={}, density={}", batch, density);
        }
    }
}
