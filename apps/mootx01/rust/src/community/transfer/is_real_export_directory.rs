//! `is_real_export_directory`: the export job's recheck of its granted
//! directory (Swift twin `isRealExportDirectory`).
//!
//! The caller holds the boundary: the granted directory may be removed or
//! replaced between plan and job, and the estate export (VaultKit
//! `ExchangeAdapter`) creates missing parents and follows a symlink, so the
//! job refuses first.
//!
//! No unit test file of its own: its tests touch the real filesystem, and
//! tests/integration/community_transfer/export_directory.rs checks it.

use std::path::Path;

/// True only when `dir` exists and is a directory whose final component is
/// not a symlink (Swift `isRealExportDirectory`). Symlinked parent components
/// still pass: the path is not canonicalized.
pub(super) fn is_real_export_directory(dir: &Path) -> bool {
    std::fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir())
}
