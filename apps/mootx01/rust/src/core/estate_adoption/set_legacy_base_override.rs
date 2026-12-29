//! `set_legacy_base_override`, the setter of the legacy-base test seam.

use std::path::PathBuf;

use super::legacy_base_override::LEGACY_BASE_OVERRIDE;

/// Test seam setter. `None` restores the real per-host resolution.
pub fn set_legacy_base_override(dir: Option<PathBuf>) {
    *LEGACY_BASE_OVERRIDE.lock().unwrap_or_else(|p| p.into_inner()) = dir;
}
