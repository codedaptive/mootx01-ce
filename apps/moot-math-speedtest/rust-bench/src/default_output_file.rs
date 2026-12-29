use std::path::PathBuf;

use crate::default_output_dir;

/// Default output file of a bench that writes one file, such as
/// `fdc-rust.json`, inside `default_output_dir`. The caller creates the folder.
pub fn default_output_file(date: &str, hw: &str, file_name: &str) -> PathBuf {
    default_output_dir(date, hw).join(file_name)
}

#[cfg(test)]
mod tests;
