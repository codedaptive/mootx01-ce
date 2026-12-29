//! The production model-directory resolver over the configured data directory
//! and the installed share.

use std::path::{Path, PathBuf};

use super::model_directory_resolving::ModelDirectoryResolving;

/// The production resolver: `corpus_kit_providers::model_dir_for`, which
/// searches the configured directory (`<data_dir>/models/<id>`) and then the
/// installed share (`moot_product_identity::installed_share`). Serve entry points install it with
/// `EstateCoordinator::set_model_directory_resolver` BEFORE the estate is
/// opened and wired, so the `"encoder"` activation can find the model;
/// without it the coordinator keeps `NilModelDirectoryResolver` and every
/// estate runs lexical-only.
#[derive(Debug, Clone)]
pub struct BundledModelDirectoryResolver {
    /// The mootx01 configuration directory (search slot 1,
    /// `<data_dir>/models/<id>`).
    data_dir: PathBuf,
}

impl BundledModelDirectoryResolver {
    /// Create the resolver over `data_dir`.
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        BundledModelDirectoryResolver { data_dir: data_dir.into() }
    }

    /// The data directory the resolver searches first.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }
}

impl ModelDirectoryResolving for BundledModelDirectoryResolver {
    fn model_dir_for(&self, model_id: &str) -> Option<PathBuf> {
        corpus_kit_providers::model_dir_for(model_id, &self.data_dir)
    }
}
