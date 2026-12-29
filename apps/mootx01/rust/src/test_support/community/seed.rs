//! `seed`: writes the migrating operation sidecar into `dir`.

use std::fs;
use tempfile::TempDir;

use super::community_fake_constants::OPERATION;

pub fn seed(dir: &TempDir) { fs::write(dir.path().join("operation-state.json"), OPERATION).unwrap(); }
