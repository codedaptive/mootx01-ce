//! `stage_options`: the options a stage file is created with, one arm per platform.

use std::fs::OpenOptions;

/// The options `stage` is created with, also used by `publish_exclusive` to
/// create `path` when the filesystem has no hard links.
#[cfg(unix)]
pub(crate) fn stage_options() -> OpenOptions {
    use std::os::unix::fs::OpenOptionsExt;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW);
    options
}

#[cfg(windows)]
pub(crate) fn stage_options() -> OpenOptions {
    use crate::windows_merge_lock_api::WindowsMergeLockApi;
    use std::os::windows::fs::OpenOptionsExt;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).custom_flags(WindowsMergeLockApi::FILE_FLAG_OPEN_REPARSE_POINT);
    options
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn stage_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    options
}
