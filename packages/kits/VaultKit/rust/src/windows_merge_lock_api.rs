//! `WindowsMergeLockApi`: the export-manifest merge's lock on Windows.
//!
//! Holds two `unsafe` blocks, the hand-declared kernel32 `LockFileEx` and
//! `UnlockFileEx` calls: the crate takes no Windows bindings crate, and std's
//! `File::lock` needs a newer toolchain than the crate's rust-version.

use crate::merge_lock_api::MergeLockApi;
use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

/// `MergeLockApi` over a Windows file handle: `LockFileEx` on the whole file.
pub(crate) struct WindowsMergeLockApi;

impl WindowsMergeLockApi {
    /// winbase.h: open a final reparse point (a link) as itself, never its target.
    pub(crate) const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
}

/// minwinbase.h `OVERLAPPED`; `offset` and `offset_high` are its union's
/// struct arm. Zeroed, it names the range starting at byte 0.
#[repr(C)]
struct Overlapped {
    internal: usize,
    internal_high: usize,
    offset: u32,
    offset_high: u32,
    h_event: *mut c_void,
}

impl Overlapped {
    fn zeroed() -> Self {
        Overlapped { internal: 0, internal_high: 0, offset: 0, offset_high: 0, h_event: std::ptr::null_mut() }
    }
}

/// minwinbase.h. Without `LOCKFILE_FAIL_IMMEDIATELY` the call waits for the
/// lock, as unix's `flock(LOCK_EX)` does.
const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x2;

#[link(name = "kernel32")]
extern "system" {
    fn LockFileEx(
        file: *mut c_void,
        flags: u32,
        reserved: u32,
        bytes_low: u32,
        bytes_high: u32,
        overlapped: *mut Overlapped,
    ) -> i32;
    fn UnlockFileEx(
        file: *mut c_void,
        reserved: u32,
        bytes_low: u32,
        bytes_high: u32,
        overlapped: *mut Overlapped,
    ) -> i32;
}

impl MergeLockApi for WindowsMergeLockApi {
    type Handle = File;

    /// std opens through `CreateFileW` and passes the custom flag on, so the
    /// no-follow open needs no hand-declared `CreateFileW`.
    fn open(&self, path: &Path) -> io::Result<File> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .custom_flags(Self::FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
    }

    /// std reads the handle's reparse tag: name-surrogate reparse points
    /// (symbolic links, junctions, mount points) are links; other reparse
    /// points, such as cloud placeholders, are not, so only links are refused,
    /// as unix's `O_NOFOLLOW` refuses only links.
    fn is_link(&self, handle: &File) -> io::Result<bool> {
        Ok(handle.metadata()?.file_type().is_symlink())
    }

    /// The whole file (`u32::MAX` in both halves of the length), exclusive and
    /// waiting, as unix's `flock` locks the whole file.
    fn lock(&self, handle: &File) -> io::Result<()> {
        let mut overlapped = Overlapped::zeroed();
        // SAFETY: the handle is borrowed from `handle`, which is open for the
        // whole call; `overlapped` is a live, initialized repr(C) OVERLAPPED
        // that outlives this synchronous call; only `File` closes the handle.
        let locked = unsafe {
            LockFileEx(handle.as_raw_handle(), LOCKFILE_EXCLUSIVE_LOCK, 0, u32::MAX, u32::MAX, &mut overlapped)
        };
        if locked == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Closing the handle releases the lock too, but not at once, so Microsoft
    /// recommends unlocking explicitly; a failed unlock is left to the close.
    fn unlock(&self, handle: &File) {
        let mut overlapped = Overlapped::zeroed();
        // SAFETY: as in `lock`: a live borrowed handle and a live, initialized
        // OVERLAPPED for this synchronous call; only `File` closes the handle.
        let _ = unsafe { UnlockFileEx(handle.as_raw_handle(), 0, u32::MAX, u32::MAX, &mut overlapped) };
    }
}
