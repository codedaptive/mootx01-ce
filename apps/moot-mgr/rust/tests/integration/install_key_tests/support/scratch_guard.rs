// `ScratchGuard`: removes a real-binary test's scratch HOME when the test ends.

use std::path::PathBuf;

/// Removes a scratch directory when the owning test ends, pass or fail, so a
/// failed run leaves no HOME behind.
#[cfg(unix)]
pub(crate) struct ScratchGuard(pub(crate) PathBuf);

#[cfg(unix)]
impl Drop for ScratchGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
