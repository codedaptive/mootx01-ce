use std::path::PathBuf;

use genius_locus_kit::ModelDirectoryResolving;

pub struct FixedDirectoryResolver(pub PathBuf);

impl ModelDirectoryResolving for FixedDirectoryResolver {
    fn model_dir_for(&self, _model_id: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }
}
