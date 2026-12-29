//! `MergeLockApi`: the platform calls the export-manifest merge's lock makes,
//! behind a trait so `with_merge_lock`'s order of calls is tested with a fake.

use std::io;
use std::path::Path;

/// Opening, checking, locking and unlocking the merge's lock file.
// Implemented by the Windows build and the unit tests' fake.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(crate) trait MergeLockApi {
    /// The open lock file. Dropping it closes the file.
    type Handle;

    /// Open the lock file at `path` for reading and writing, creating it when
    /// absent. Never truncates it, and never follows a link at the final
    /// component: a link there is opened as itself.
    fn open(&self, path: &Path) -> io::Result<Self::Handle>;

    /// Whether the entry `handle` opened is itself a link.
    fn is_link(&self, handle: &Self::Handle) -> io::Result<bool>;

    /// Take an exclusive lock on the whole file, waiting until it is free.
    fn lock(&self, handle: &Self::Handle) -> io::Result<()>;

    /// Release the lock `lock` took.
    fn unlock(&self, handle: &Self::Handle);
}
