// codechi:test zit
//! The fixture's parameters and index vectors match the Rust port.

use corpus_kit_providers::{ri_index_vector, RI_DIMENSION, RI_NONZEROS, RI_PROJECTION_SEED, RI_WINDOW};

use super::support::*;

// MARK: - Parameter conformance

/// The fixture parameters must match the Rust constants.
///
/// If this test fails, either the constants in `random_indexing/ri_*.rs` have
/// drifted from the Swift port, or the fixture was emitted with different
/// parameters. Regenerate the fixture after any intentional parameter change.
#[test]
fn canonical_parameters_match_constants() {
    let f = load_fixture();
    assert_eq!(f.ri_d, RI_DIMENSION, "fixture riD must match RI_DIMENSION");
    assert_eq!(f.ri_k, RI_NONZEROS, "fixture riK must match RI_NONZEROS");
    assert_eq!(f.ri_w, RI_WINDOW, "fixture riW must match RI_WINDOW");
    assert_eq!(
        f.projection_seed, RI_PROJECTION_SEED,
        "fixture projectionSeed must match RI_PROJECTION_SEED"
    );
}

// MARK: - Index vector conformance

/// For each probe term in the fixture, verify that the Rust
/// `ri_index_vector` produces the same nonzero positions and signs as
/// the Swift port. Any divergence points to a FNV hash or SplitMix64
/// PRNG difference between ports.
#[test]
fn canonical_index_vectors_match_swift() {
    let f = load_fixture();
    for entry in &f.index_vectors {
        let v = ri_index_vector(&entry.term);

        let rust_positions: Vec<usize> = v
            .iter()
            .enumerate()
            .filter(|(_, &x)| x != 0.0)
            .map(|(i, _)| i)
            .collect();
        let rust_signs: Vec<i32> = v
            .iter()
            .filter(|&&x| x != 0.0)
            .map(|&x| if x > 0.0 { 1 } else { -1 })
            .collect();

        assert_eq!(
            rust_positions, entry.nonzero_positions,
            "index vector positions mismatch for term '{}': Rust={rust_positions:?} Swift={:?}",
            entry.term, entry.nonzero_positions
        );
        assert_eq!(
            rust_signs, entry.signs,
            "index vector signs mismatch for term '{}': Rust={rust_signs:?} Swift={:?}",
            entry.term, entry.signs
        );
    }
}
