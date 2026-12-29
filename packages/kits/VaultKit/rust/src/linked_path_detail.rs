//! `LINKED_PATH_DETAIL`: the detail text of a refused link.

/// `strerror(ELOOP)` on macOS and glibc: the detail unix reports when an
/// `O_NOFOLLOW` open meets a link. Windows has no such errno, so its no-follow
/// opens refuse a link with this text, and both platforms say the same thing.
// Used by the Windows merge and read, and by the unit tests.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(crate) const LINKED_PATH_DETAIL: &str = "Too many levels of symbolic links";
