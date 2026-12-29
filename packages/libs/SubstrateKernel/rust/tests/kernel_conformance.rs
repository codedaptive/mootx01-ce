// codechi:test rit
use substrate_kernel::kernel::{KernelKind, PortableKernel, ScalarKernel, SubstrateKernel};
use substrate_types::{
    count_vector::CountVector256, fingerprint256::Fingerprint256,
    hyperplane::HyperplaneFamily, simhash,
};

const KINDS: [KernelKind; 5] = [
    KernelKind::Scalar, KernelKind::Simd, KernelKind::Neon,
    KernelKind::Avx512, KernelKind::Avx2,
];

#[test]
fn scalar_kernel_hamming_distance_matches_xor_popcount() {
    let a = Fingerprint256::new(0xAAAA_AAAA_AAAA_AAAA, 0, 0, 0);
    let b = Fingerprint256::new(0x5555_5555_5555_5555, 0, 0, 0);
    assert_eq!(ScalarKernel::new().hamming_distance_256(&a, &b), 64);
}

#[test]
fn scalar_kernel_or_reduce_is_commutative() {
    let xs = [
        Fingerprint256::new(1, 2, 4, 8),
        Fingerprint256::new(0x10, 0x20, 0x40, 0x80),
        Fingerprint256::new(0x100, 0x200, 0x400, 0x800),
    ];
    let mut reverse = xs;
    reverse.reverse();
    assert_eq!(ScalarKernel::new().or_reduce_256(&xs),
               ScalarKernel::new().or_reduce_256(&reverse));
}

#[test]
fn simhash_batch_matches_scalar_reference() {
    let family = HyperplaneFamily::generate(&[0x5A; 32], 1, 64, 1.0);
    let inputs: Vec<[u64; 1]> = (0..16u64)
        .map(|i| [i.wrapping_mul(0x9E37_79B9_7F4A_7C15)])
        .collect();
    let refs: Vec<&[u64]> = inputs.iter().map(|v| v.as_slice()).collect();
    let scalar = ScalarKernel::new();
    let expected: Vec<u64> = refs.iter().map(|input| scalar.simhash_block(input, &family)).collect();
    for kind in KINDS {
        let kernel = PortableKernel::of_kind(kind);
        let mut out = vec![0; refs.len()];
        kernel.simhash_block_batch(&refs, &family, &mut out);
        for (i, input) in refs.iter().enumerate() {
            assert_eq!(out[i], expected[i], "{kind:?}, input {i}");
            assert_eq!(out[i], kernel.simhash_block(input, &family), "{kind:?}, input {i}");
            assert_eq!(out[i], simhash::block(input, &family), "{kind:?}, input {i}");
        }
    }
}

fn batch_fixtures() -> Vec<Vec<Fingerprint256>> {
    [0, 1, 2, 3, 4, 7, 8, 16, 17, 32].into_iter().map(|count| {
        let mut state = 0xCAFE_BABEu64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        (0..count).map(|_| Fingerprint256::new(next(), next(), next(), next())).collect()
    }).collect()
}

#[test]
fn or_reduce_batch_matches_scalar_on_every_kernel() {
    let fixtures = batch_fixtures();
    let batches: Vec<&[Fingerprint256]> = fixtures.iter().map(Vec::as_slice).collect();
    let scalar = ScalarKernel::new();
    for kind in KINDS {
        let kernel = PortableKernel::of_kind(kind);
        let mut out = vec![Fingerprint256::ZERO; batches.len()];
        kernel.or_reduce_batch(&batches, &mut out);
        for (i, batch) in batches.iter().enumerate() {
            assert_eq!(out[i], scalar.or_reduce_256(batch), "{kind:?}, batch {i}");
            assert_eq!(out[i], kernel.or_reduce_256(batch), "{kind:?}, batch {i}");
        }
    }
}

#[test]
fn count_fold_batch_matches_scalar_on_every_kernel() {
    let fixtures = batch_fixtures();
    let batches: Vec<&[Fingerprint256]> = fixtures.iter().map(Vec::as_slice).collect();
    let scalar = ScalarKernel::new();
    for kind in KINDS {
        let kernel = PortableKernel::of_kind(kind);
        let mut out = vec![CountVector256::zero(); batches.len()];
        kernel.count_fold_batch(&batches, &mut out);
        for (i, batch) in batches.iter().enumerate() {
            assert_eq!(out[i], scalar.count_fold_256(batch), "{kind:?}, batch {i}");
            assert_eq!(out[i], kernel.count_fold_256(batch), "{kind:?}, batch {i}");
        }
    }
}

#[test]
fn scalar_count_fold_batch_matches_hand_counted_vectors() {
    let a = Fingerprint256::new(0x8000_0000_0000_0001, 1, 0, 0x8000_0000_0000_0000);
    let b = Fingerprint256::new(1, 1, 0, 0);
    let c = Fingerprint256::new(0x8000_0000_0000_0000, 0, 0, 0x8000_0000_0000_0000);
    let first = [a];
    let third = [a, b, c];
    let batches: [&[Fingerprint256]; 3] = [&first, &[], &third];
    let mut out = vec![CountVector256::from_parts([9; 256], 9); 3];
    ScalarKernel::new().count_fold_batch(&batches, &mut out);

    let mut first_counts = [0; 256];
    first_counts[0] = 1;
    first_counts[63] = 1;
    first_counts[64] = 1;
    first_counts[255] = 1;
    // Catches misplaced block-boundary bits in the singleton batch.
    assert_eq!(out[0], CountVector256::from_parts(first_counts, 1));
    // Catches failure to replace a pre-existing output for an empty batch.
    assert_eq!(out[1], CountVector256::from_parts([0; 256], 0));
    let mut third_counts = [0; 256];
    third_counts[0] = 2;
    third_counts[63] = 2;
    third_counts[64] = 2;
    third_counts[255] = 2;
    // Catches batch mixing and OR-reduction in place of counting.
    assert_eq!(out[2], CountVector256::from_parts(third_counts, 3));
}

#[test]
fn count_fold_full_count_column_equals_n() {
    // Without simd-nightly or the relevant AVX support, kinds fall back to scalar.
    for kind in KINDS {
        let kernel = PortableKernel::of_kind(kind);
        for n in [1u32, 2, 3, 4, 7, 8, 255, 256, 257] {
            let mut cohort = vec![Fingerprint256::new(1, 0, 0, 0x8000_0000_0000_0000);
                                  usize::try_from(n).unwrap()];
            cohort[0] = Fingerprint256::new(3, 0, 0, 0x8000_0000_0000_0000);
            let mut expected = [0; 256];
            expected[0] = n;
            expected[1] = 1;
            expected[255] = n;
            let folded = kernel.count_fold_256(&cohort);
            assert_eq!(folded.counts(), &expected, "{kind:?}, n={n}, single");
            assert_eq!(folded.n(), n, "{kind:?}, n={n}, single");
            let mut out = [CountVector256::zero()];
            kernel.count_fold_batch(&[&cohort], &mut out);
            assert_eq!(out[0].counts(), &expected, "{kind:?}, n={n}, batch");
            assert_eq!(out[0].n(), n, "{kind:?}, n={n}, batch");
        }
    }
}

#[test]
fn hamming_top_k_huge_k_returns_all_candidates_on_every_kernel() {
    let candidates = [
        Fingerprint256::new(0b111, 0, 0, 0),
        Fingerprint256::new(0, 1, 0, 0),
        Fingerprint256::new(0, 0, 0b1111, 0),
        Fingerprint256::new(0, 0, 0, 0b11),
    ];
    for kind in KINDS {
        let kernel = PortableKernel::of_kind(kind);
        assert_eq!(kernel.hamming_top_k(&Fingerprint256::ZERO, &candidates, usize::MAX),
                   vec![(1, 1), (3, 2), (0, 3), (2, 4)], "{kind:?}");
    }
}

#[test]
fn popcount64_matches_reference_on_every_kernel() {
    let scalar = ScalarKernel::new();
    for kind in KINDS {
        let kernel = PortableKernel::of_kind(kind);
        for x in [0, 1, u64::MAX, 0xAAAA_AAAA_AAAA_AAAA, 0x5555_5555_5555_5555, 1 << 63] {
            assert_eq!(kernel.popcount64(x), x.count_ones(), "{kind:?}, {x:#x}");
            assert_eq!(kernel.popcount64(x), scalar.popcount64(x), "{kind:?}, {x:#x}");
        }
    }
}

#[test]
fn simhash_single_matches_reference_on_every_kernel() {
    let inputs = [0, 1, 0xAAAA_AAAA_AAAA_AAAA, 0x8000_0000_0000_0000];
    let families: Vec<HyperplaneFamily> = [1u8, 2, 3, 4].into_iter().enumerate()
        .map(|(index, seed)| HyperplaneFamily::generate(&[seed; 32], index, 64, 1.0))
        .collect();
    let blocks: [u64; 4] = std::array::from_fn(|i| simhash::block(&[inputs[i]], &families[i]));
    let reference = Fingerprint256::new(blocks[0], blocks[1], blocks[2], blocks[3]);
    let scalar = ScalarKernel::new();
    let blocks: [u64; 4] = std::array::from_fn(|i| scalar.simhash_block(&[inputs[i]], &families[i]));
    let scalar_result = Fingerprint256::new(blocks[0], blocks[1], blocks[2], blocks[3]);
    assert_eq!(scalar_result, reference);
    for kind in KINDS {
        let kernel = PortableKernel::of_kind(kind);
        let blocks: [u64; 4] = std::array::from_fn(|i| kernel.simhash_block(&[inputs[i]], &families[i]));
        let result = Fingerprint256::new(blocks[0], blocks[1], blocks[2], blocks[3]);
        assert_eq!(result, scalar_result, "{kind:?}");
        assert_eq!(result, reference, "{kind:?}");
    }
}
