//! `build_for_tests`: the dev-only re-export of `build` for the lattice install test.
use std::path::Path;
use genius_locus_kit::lattice_scoring::LatticeScorerActivation;

use super::build;

/// Dev-only, not product API: `build` for the lattice install test in
/// rust/tests/integration, re-exported as `child_launch_test_seams::lattice_scorer_build`.
/// Compiled only under cfg(test) or the dev-only `test-seams` feature.
pub fn build_for_tests(directory: &Path) -> Option<LatticeScorerActivation> {
    build(directory)
}
