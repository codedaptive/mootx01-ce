//! The test seam the adoption reads for the old base directory.

use std::path::PathBuf;

/// Test seam: the old base directory the capsule reads, so a test on any host
/// can drive the Windows-only path over a fabricated layout. Process-global,
/// so tests that set it hold one lock for the whole test program.
pub(super) static LEGACY_BASE_OVERRIDE: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);
