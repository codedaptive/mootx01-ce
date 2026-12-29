//! `with_merge_lock`: run the export-manifest merge under its cross-process
//! lock, with unix's refusal of a linked lock file.

use crate::error::VaultKitError;
use crate::io_error::io_error;
use crate::linked_path_detail::LINKED_PATH_DETAIL;
use crate::merge_lock_api::MergeLockApi;
use std::path::Path;

const CANNOT_OPEN: &str = "Cannot open the export manifest lock";

/// Open the lock file at `path` through `api`, refuse it when it is a link,
/// lock it exclusively, run `body`, then unlock and close it. `body`'s result
/// is returned unchanged; the unlock runs whether `body` returns `Ok`, `Err`
/// or panics. A link is refused as unix's `O_NOFOLLOW` open refuses it,
/// "Cannot open the export manifest lock: Too many levels of symbolic links",
/// and is never locked. Every failure is `VaultKitError::AdapterError`.
// Called by the Windows merge and the unit tests.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(crate) fn with_merge_lock<A: MergeLockApi, T>(
    api: &A,
    path: &Path,
    body: impl FnOnce() -> Result<T, VaultKitError>,
) -> Result<T, VaultKitError> {
    let handle = api.open(path).map_err(|error| io_error(CANNOT_OPEN, &error))?;
    if api.is_link(&handle).map_err(|error| io_error(CANNOT_OPEN, &error))? {
        return Err(VaultKitError::AdapterError(format!("{CANNOT_OPEN}: {LINKED_PATH_DETAIL}")));
    }
    api.lock(&handle).map_err(|error| io_error("Cannot lock the export manifest", &error))?;
    // Declared after `handle`, so it drops first: unlock, then close.
    let _unlock = Unlock { api, handle: &handle };
    body()
}

/// Unlocks the handle when dropped, so a panicking body still releases the lock.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
struct Unlock<'a, A: MergeLockApi> {
    api: &'a A,
    handle: &'a A::Handle,
}

impl<A: MergeLockApi> Drop for Unlock<'_, A> {
    fn drop(&mut self) {
        self.api.unlock(self.handle);
    }
}
