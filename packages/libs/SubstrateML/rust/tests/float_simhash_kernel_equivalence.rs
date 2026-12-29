// codechi:test rit
//! Equivalence: `substrate_kernel`'s `float_simhash_project`
//! (scalar reference) reproduces `substrate_ml::float_simhash::project`
//! bit-for-bit, via planes materialized by `float_simhash::planes`. This is the
//! bit-identity gate between the two generate-then-apply paths: both
//! `substrate_ml::float_simhash::project` and `substrate_kernel`'s
//! `float_simhash_project` materialize planes then project. One test per seed
//! checks the dimension sweep.

use substrate_kernel::kernel::{ScalarKernel, SubstrateKernel};
use substrate_ml::float_simhash;
use substrate_types::Fingerprint256;

const SEEDS: [u64; 4] = [0, 1, 0x4644_435F_5631_5F50, 0xDEAD_BEEF_CAFE_F00D];

/// Checks scalar-kernel equivalence across all dimensions for one seed.
fn check_scalar_kernel_matches_oracle(seed: u64) {
    let kernel = ScalarKernel;
    let dims = [1usize, 8, 256, 384, 768];
    for &dim in &dims {
        // Sign-mixed vector so per-hyperplane sums land near zero — the
        // regime where a reordered reduction would flip a bit.
        let v: Vec<f32> = (0..dim).map(|i| ((i * 31 % 13) as f32) - 6.0).collect();
        let expected = float_simhash::project(&v, seed);
        let planes = float_simhash::planes(seed, dim);
        let got = kernel.float_simhash_project(&v, &planes);
        assert_eq!(got, expected, "mismatch at seed={seed} dim={dim}");
    }
}

/// The scalar kernel matches the oracle for the zero seed.
#[test]
fn scalar_kernel_matches_oracle_seed_zero() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_scalar_kernel_matches_oracle(SEEDS[0]);
}

/// The scalar kernel matches the oracle for the one seed.
#[test]
fn scalar_kernel_matches_oracle_seed_one() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_scalar_kernel_matches_oracle(SEEDS[1]);
}

/// The scalar kernel matches the oracle for the ASCII-tag seed.
#[test]
fn scalar_kernel_matches_oracle_seed_ascii_tag() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_scalar_kernel_matches_oracle(SEEDS[2]);
}

/// The scalar kernel matches the oracle for the dead-beef seed.
#[test]
fn scalar_kernel_matches_oracle_seed_dead_beef() {
    // Kernel selection can emit into another test's enabled Intellectus sink.
    let _guard = crate::serial::global_lock();
    check_scalar_kernel_matches_oracle(SEEDS[3]);
}

#[test]
fn empty_vector_projects_to_zero() {
    let kernel = ScalarKernel;
    let planes = float_simhash::planes(1, 0);
    let got = kernel.float_simhash_project(&[], &planes);
    assert_eq!(got, float_simhash::project(&[], 1));
    assert_eq!(got, Fingerprint256::ZERO);
}
