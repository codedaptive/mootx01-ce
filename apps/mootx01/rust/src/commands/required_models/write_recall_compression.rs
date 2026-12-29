use std::path::Path;

use super::{recall_compression_values, set_recall_compression, Package};

pub(crate) fn write_recall_compression(package: &Package, package_dir: &Path, settings_dir: &Path) -> Vec<String> {
    let values = recall_compression_values(package, package_dir);
    if values.is_empty() { return Vec::new(); }
    match set_recall_compression(settings_dir, &values) {
        Ok(outcomes) => outcomes.iter().map(|outcome| outcome.line()).collect(),
        Err(reason) => vec![format!("✗ recall_compression: the settings could not be written: {reason}")],
    }
}
