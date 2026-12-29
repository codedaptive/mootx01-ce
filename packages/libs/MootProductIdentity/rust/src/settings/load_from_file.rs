// settings/load_from_file.rs — load the product settings from a named file.

use super::{parse_settings, ProductSettings};
use std::path::Path;

/// Internal loader with the file name as a parameter (for unit tests in this crate).
pub(crate) fn load_from_file(config_dir: &Path, file_name: &str) -> ProductSettings {
    let path = config_dir.join(file_name);
    let data = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(_) => return ProductSettings::default(),
    };
    parse_settings(&data)
}
