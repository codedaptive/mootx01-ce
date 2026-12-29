//! `test_package`: `fact_finders_runtime::test_package`, which is `pub(super)`,
//! for the judge route test. Dev-only, not product API.

use std::path::{Path, PathBuf};

pub fn test_package(root: &Path) -> (PathBuf, String) {
    crate::process_model_runtime::fact_finders_runtime::test_package(root)
}
