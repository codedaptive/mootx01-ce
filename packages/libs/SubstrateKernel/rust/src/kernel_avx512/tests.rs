use super::*;
use crate::kernel::SubstrateKernel;
use substrate_types::fingerprint256::Fingerprint256;

#[test]
fn avx512_kernel_reports_correct_kind() {
    // The dispatcher uses kind() to confirm it returned the right
    // backend. Avx512HammingKernel must report Avx512, not Scalar.
    assert_eq!(Avx512HammingKernel::new().kind(), KernelKind::Avx512);
}

#[test]
fn hamming_distance_256_matches_scalar_reference() {
    // Verifies that both paths (VPOPCNTQ when available, scalar
    // fallback when not) produce the same result as the scalar
    // XOR + count_ones reference. This test passes on all x86_64
    // hosts regardless of whether VPOPCNTDQ is present.
    let pairs: &[(Fingerprint256, Fingerprint256)] = &[
        // Hand-picked pairs: mixed bits, all-ones against zero, zero against zero.
        (
            Fingerprint256::new(0xCAFEBABEDEADBEEF, 0x0123456789ABCDEF,
                                0xFEDCBA9876543210, 0x1122334455667788),
            Fingerprint256::new(0x0000000000000000, 0xFFFFFFFFFFFFFFFF,
                                0xCAFEBABEDEADBEEF, 0x8877665544332211),
        ),
        (
            Fingerprint256::new(0xFFFFFFFFFFFFFFFF, 0xFFFFFFFFFFFFFFFF,
                                0xFFFFFFFFFFFFFFFF, 0xFFFFFFFFFFFFFFFF),
            Fingerprint256::ZERO,
        ),
        (Fingerprint256::ZERO, Fingerprint256::ZERO),
    ];
    let kernel = Avx512HammingKernel::new();
    for (a, b) in pairs {
        let expected = (a.block0 ^ b.block0).count_ones()
                     + (a.block1 ^ b.block1).count_ones()
                     + (a.block2 ^ b.block2).count_ones()
                     + (a.block3 ^ b.block3).count_ones();
        assert_eq!(kernel.hamming_distance_256(a, b), expected,
            "hamming_distance_256 diverged from scalar reference");
    }
}

#[test]
fn hamming_distance_batch_matches_scalar_reference() {
    // 64 candidates: 8 full main-loop iterations and an empty tail.
    // Uses the vector path when VPOPCNTDQ is present, the scalar loop otherwise.
    let mut state: u64 = 0xCAFEBABEDEADBEEF;
    let mut next = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let probe = Fingerprint256::new(next(), next(), next(), next());
    let candidates: Vec<Fingerprint256> = (0..64)
        .map(|_| Fingerprint256::new(next(), next(), next(), next()))
        .collect();

    let kernel = Avx512HammingKernel::new();
    let mut got = vec![0u32; candidates.len()];
    kernel.hamming_distance_batch(&probe, &candidates, &mut got);

    for (i, (cand, &d)) in candidates.iter().zip(got.iter()).enumerate() {
        let expected = (probe.block0 ^ cand.block0).count_ones()
                     + (probe.block1 ^ cand.block1).count_ones()
                     + (probe.block2 ^ cand.block2).count_ones()
                     + (probe.block3 ^ cand.block3).count_ones();
        assert_eq!(d, expected, "batch distance mismatch at index {}", i);
    }
}

#[test]
fn hamming_top_k_matches_scalar_kernel() {
    // The two-phase AVX-512 top-K must produce the same result as
    // ScalarKernel for the same probe, candidates, and K.
    use crate::kernel::ScalarKernel;
    let mut state: u64 = 0xCAFEBABEDEADBEEF;
    let mut next = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let probe = Fingerprint256::new(next(), next(), next(), next());
    let candidates: Vec<Fingerprint256> = (0..200)
        .map(|_| Fingerprint256::new(next(), next(), next(), next()))
        .collect();

    let avx = Avx512HammingKernel::new();
    let scalar = ScalarKernel::new();
    for k in [1, 5, 10, 20] {
        let avx_result   = avx.hamming_top_k(&probe, &candidates, k);
        let scalar_result = scalar.hamming_top_k(&probe, &candidates, k);
        assert_eq!(avx_result, scalar_result,
            "hamming_top_k diverged from ScalarKernel at k={}", k);
    }
}
