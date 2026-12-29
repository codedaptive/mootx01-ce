use std::path::PathBuf;

use crate::default_output_dir_in;

/// `default_output_dir_in` for this crate's own manifest directory, fixed at
/// build time: a binary writes into the tree it was built in.
pub fn default_output_dir(date: &str, hw: &str) -> PathBuf {
    default_output_dir_in(env!("CARGO_MANIFEST_DIR"), date, hw)
}

#[cfg(test)]
mod tests;
