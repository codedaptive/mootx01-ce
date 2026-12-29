//! Whether the key-file publish failed because the key directory cannot hold a hard link, per platform.

#[cfg(unix)]
use crate::link_unsupported;

/// Whether the key-file publish failed because the key directory cannot hold a
/// hard link, which `create_key_file_seamed` refuses on (no other route). On unix
/// this is `link_unsupported` (EPERM, EXDEV, ENOTSUP, EOPNOTSUPP), the same
/// predicate with which the backup record turns to its no-replace rename.
#[cfg(unix)]
pub(crate) fn key_link_unsupported(error: &std::io::Error) -> bool {
    link_unsupported(error)
}

/// Windows: `std::fs::hard_link` (CreateHardLinkW) reports a volume without hard
/// links as `ErrorKind::Unsupported` or one of the raw OS errors 1
/// (ERROR_INVALID_FUNCTION), 17 (ERROR_NOT_SAME_DEVICE) or 50
/// (ERROR_NOT_SUPPORTED). Compiled only on Windows and untested here: no make
/// target in this zone builds for Windows.
#[cfg(windows)]
pub(crate) fn key_link_unsupported(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::Unsupported
        || matches!(error.raw_os_error(), Some(1 | 17 | 50))
}

/// Any other platform: no error is read as "cannot hold a hard link", so a
/// failed publish is reported as `create: <os>`.
#[cfg(not(any(unix, windows)))]
pub(crate) fn key_link_unsupported(_error: &std::io::Error) -> bool {
    false
}
