//! commands/key_target.rs — the registry key the upgrade's owner-only pass
//! checks and restricts after the files (S-570).

use std::io;
use std::path::PathBuf;

/// A registry key the pass restricts after the files, with the name failures
/// and refusals carry. `owned_by_runner` answers `Ok(None)` when the key is absent.
pub(crate) struct KeyTarget<'a> {
    pub name: PathBuf,
    pub owned_by_runner: &'a mut dyn FnMut() -> io::Result<Option<bool>>,
    pub restrict: &'a mut dyn FnMut() -> io::Result<()>,
}
