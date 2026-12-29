//! The record `mootx01 models install` writes into every package it places
//! (`model-package.json` at the package root), the weights ID it carries, and
//! the JSON reading rules every model package manifest shares.
//!
//! Activation verifies a package directory that carries a record against it
//! before any descriptor is built: the directory must hold exactly the listed
//! files, each a regular file of its pinned size, checked before any byte is
//! read (an oversized file is never read), then of its pinned sha256. A
//! directory without a record (a hand-set development path) is not checked
//! here; the runtime manager still verifies each asset against the descriptor
//! before and after every load.

mod first_wins_value;
mod deserialize_for_first_wins_value;
mod parse_first_wins_json;
mod json_integer_literal;
mod is_valid_weights_id;
mod is_model_package_id;
mod is_package_path;
mod pinned_file;
mod installed_model_package;
mod installed_model_package_impl;
mod files_under;
#[cfg(test)]
mod files_under_tests;
mod verify_pinned_file;
mod streamed_sha256;
mod regular_files_under;
#[cfg(test)]
mod tests;

pub use first_wins_value::*;
pub use parse_first_wins_json::*;
pub use json_integer_literal::*;
pub use is_valid_weights_id::*;
pub use is_model_package_id::*;
pub use is_package_path::*;
pub use pinned_file::*;
pub use installed_model_package::*;
pub use verify_pinned_file::*;
pub use streamed_sha256::*;
pub use regular_files_under::*;
#[cfg(test)]
use sha2::{Digest, Sha256};

/// The record's file name, at the package root.
pub const INSTALLED_PACKAGE_FILE: &str = "model-package.json";
/// The only record layout this product reads.
pub const INSTALLED_PACKAGE_SCHEMA_VERSION: i64 = 1;
/// A record lists file names and digests; anything larger is refused unread.
pub const INSTALLED_PACKAGE_MAXIMUM_BYTES: u64 = 1 << 20;
