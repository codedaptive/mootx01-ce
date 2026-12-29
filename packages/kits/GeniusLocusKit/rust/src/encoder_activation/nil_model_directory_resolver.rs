//! The default model-directory resolver, which finds no model on this device.

use std::path::PathBuf;

use super::model_directory_resolving::ModelDirectoryResolving;

/// The default resolver: no model directories on this device.
#[derive(Debug, Default, Clone, Copy)]
pub struct NilModelDirectoryResolver;

impl ModelDirectoryResolving for NilModelDirectoryResolver {
    fn model_dir_for(&self, _model_id: &str) -> Option<PathBuf> {
        None
    }
}
