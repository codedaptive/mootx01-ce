// codechi:test rit
//! Batch equivalence: `float_simhash::project_batch(vectors, seed)` returns one
//! entry per input, and entry `i` equals `float_simhash::project(vectors[i], seed)`
//! bit for bit. Empty slices project to `Fingerprint256::ZERO` on both paths.
//!
//! Vectors come from `v`, whose sign-mixed components can produce sums near
//! zero, where a reordered reduction could flip a bit. Batch counts
//! include 1 (the single-vector batch), 2 (the first count `project_batch`
//! groups), 3 and 4, which straddle SimdKernel's batch crossover at 4 when the
//! dispatch kernel is SimdKernel, and 7, odd and above both. Neither port has a
//! wider batch path. One test per seed checks the grid, matching the Swift twins
//! uniformBatchesMatchPerVectorProjectSeedZero,
//! uniformBatchesMatchPerVectorProjectSeedOne,
//! uniformBatchesMatchPerVectorProjectSeedAsciiTag, and
//! uniformBatchesMatchPerVectorProjectSeedDeadBeef.

use substrate_ml::float_simhash;
use substrate_types::Fingerprint256;

const SEEDS: [u64; 4] = [0, 1, 0x4644_435F_5631_5F50, 0xDEAD_BEEF_CAFE_F00D];
const DIMS: [usize; 3] = [1, 7, 384];
const COUNTS: [usize; 7] = [0, 1, 2, 3, 4, 5, 7];

/// Sign-mixed test vector of length `dim`. `salt` shifts the pattern so that
/// members of one batch differ from each other. Values lie in [-6, 6].
fn v(dim: usize, salt: usize) -> Vec<f32> {
    (0..dim)
        .map(|i| ((i * 31 + salt * 7) % 13) as f32 - 6.0)
        .collect()
}

/// Element-wise equality with a failure message that names the batch shape.
/// The length is compared first so a short result fails on the length rather
/// than on an out-of-range element access.
fn assert_elementwise_eq(got: &[Fingerprint256], expected: &[Fingerprint256], ctx: &str) {
    assert_eq!(got.len(), expected.len(), "length mismatch: {ctx}");
    for (i, (g, e)) in got.iter().zip(expected).enumerate() {
        assert_eq!(g, e, "element {i} mismatch: {ctx}");
    }
}

/// Checks the dimension x count grid for one seed, with batch member `k` equal to `v(dim, k)`.
fn check_uniform_batches(seed: u64) {
    for &dim in &DIMS {
        for &count in &COUNTS {
            let owned: Vec<Vec<f32>> = (0..count).map(|k| v(dim, k)).collect();
            let refs: Vec<&[f32]> = owned.iter().map(Vec::as_slice).collect();
            let got = float_simhash::project_batch(&refs, seed);
            let expected: Vec<Fingerprint256> = refs
                .iter()
                .map(|&x| float_simhash::project(x, seed))
                .collect();
            let ctx = format!("seed={seed} dim={dim} count={count}");
            assert_elementwise_eq(&got, &expected, &ctx);
        }
    }
}

/// Uniform batches match per-vector projection for the zero seed.
#[test]
fn uniform_batches_match_per_vector_project_seed_zero() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_uniform_batches(SEEDS[0]);
}

/// Uniform batches match per-vector projection for the one seed.
#[test]
fn uniform_batches_match_per_vector_project_seed_one() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_uniform_batches(SEEDS[1]);
}

/// Uniform batches match per-vector projection for the ASCII-tag seed.
#[test]
fn uniform_batches_match_per_vector_project_seed_ascii_tag() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_uniform_batches(SEEDS[2]);
}

/// Uniform batches match per-vector projection for the dead-beef seed.
#[test]
fn uniform_batches_match_per_vector_project_seed_dead_beef() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_uniform_batches(SEEDS[3]);
}

/// Checks that mixed dimensions 384, 7 and 1 with interleaved empties project independently for one seed.
fn check_mixed_dimension_batch(seed: u64) {
    let owned: Vec<Vec<f32>> = vec![
        v(384, 0),
        Vec::new(),
        v(7, 1),
        v(384, 2),
        v(1, 3),
        v(384, 4),
        v(7, 5),
        v(384, 6),
        v(384, 7),
    ];
    let refs: Vec<&[f32]> = owned.iter().map(Vec::as_slice).collect();
    let got = float_simhash::project_batch(&refs, seed);
    let expected: Vec<Fingerprint256> = refs
        .iter()
        .map(|&x| float_simhash::project(x, seed))
        .collect();
    assert_elementwise_eq(&got, &expected, &format!("mixed batch seed={seed}"));
    assert_eq!(
        got.get(1),
        Some(&Fingerprint256::ZERO),
        "empty slice at index 1 must project to ZERO, seed={seed}"
    );
}

/// A mixed-dimension batch matches per-vector projection for the zero seed.
#[test]
fn mixed_dimension_batch_matches_per_vector_project_seed_zero() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_mixed_dimension_batch(SEEDS[0]);
}

/// A mixed-dimension batch matches per-vector projection for the one seed.
#[test]
fn mixed_dimension_batch_matches_per_vector_project_seed_one() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_mixed_dimension_batch(SEEDS[1]);
}

/// A mixed-dimension batch matches per-vector projection for the ASCII-tag seed.
#[test]
fn mixed_dimension_batch_matches_per_vector_project_seed_ascii_tag() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_mixed_dimension_batch(SEEDS[2]);
}

/// A mixed-dimension batch matches per-vector projection for the dead-beef seed.
#[test]
fn mixed_dimension_batch_matches_per_vector_project_seed_dead_beef() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_mixed_dimension_batch(SEEDS[3]);
}

/// Three empty slices: every position must be `Fingerprint256::ZERO` for every seed.
#[test]
fn project_batch_all_empty_slices_are_zero() {
    let empty: [&[f32]; 3] = [&[], &[], &[]];
    for &seed in &SEEDS {
        let got = float_simhash::project_batch(&empty, seed);
        assert_eq!(
            got.len(),
            3,
            "length mismatch for all-empty batch of 3, seed={seed}"
        );
        for (i, fp) in got.iter().enumerate() {
            assert_eq!(
                fp,
                &Fingerprint256::ZERO,
                "element {i} of all-empty batch is not ZERO, seed={seed}"
            );
        }
    }
}

/// An empty input batch returns an empty `Vec` for every seed.
#[test]
fn project_batch_empty_input_is_empty() {
    let none: [&[f32]; 0] = [];
    for &seed in &SEEDS {
        let got = float_simhash::project_batch(&none, seed);
        assert!(
            got.is_empty(),
            "empty input must give an empty Vec, got len={} seed={seed}",
            got.len()
        );
    }
}
