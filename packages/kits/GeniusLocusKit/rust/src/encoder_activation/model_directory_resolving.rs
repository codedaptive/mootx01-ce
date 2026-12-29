//! The model-directory resolver seam: where a model's files are on this
//! device.

use std::path::PathBuf;

pub trait ModelDirectoryResolving: Send + Sync {
    /// Directory for `model_id`, or `None` when this device has no copy.
    fn model_dir_for(&self, model_id: &str) -> Option<PathBuf>;
}
