//! `build`: the lattice scorer activation from the settings in a directory; `None` without the native classifier.
#[cfg(feature="native-classifier")]
use std::path::Path;
#[cfg(feature="native-classifier")]
use genius_locus_kit::lattice_scoring::LatticeScorerActivation;

#[cfg(feature="native-classifier")]
use super::build_with;

#[cfg(not(feature="native-classifier"))]
pub(crate) fn build(_directory: &std::path::Path) -> Option<genius_locus_kit::lattice_scoring::LatticeScorerActivation> {
    None
}

#[cfg(feature="native-classifier")]
pub(crate) fn build(directory: &Path) -> Option<LatticeScorerActivation> {
    build_with(directory, || {
        crate::runtime::configure_mootai_child_from_settings(Some(directory));
        crate::process_model_runtime::manager()
    })
}
