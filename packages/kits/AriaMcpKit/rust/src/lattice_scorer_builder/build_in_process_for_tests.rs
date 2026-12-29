use std::path::Path;
use genius_locus_kit::lattice_scoring::LatticeScorerActivation;

use super::build_with;

pub fn build_in_process_for_tests(directory: &Path) -> Option<LatticeScorerActivation> {
    build_with(directory, crate::process_model_runtime::in_process_manager)
}
