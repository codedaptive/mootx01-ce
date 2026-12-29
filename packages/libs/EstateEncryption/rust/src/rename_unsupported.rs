//! Whether a no-replace rename error says the folder cannot rename without replacing.

use crate::rename_errno;

/// Whether `error` from `rename_no_replace` says the filesystem or the kernel
/// cannot rename without replacing, which `write_backup_record_file_seamed`
/// refuses on (`BackupFileError::NoAtomicPublish`): `ENOTSUP`, `EOPNOTSUPP`,
/// `EINVAL` or `ENOSYS` (see `rename_errno`). The raw errno is read, as
/// `link_unsupported`
/// does. Any other errno, `EEXIST` aside, is a failed write. Unix only, like
/// the rename route itself.
#[cfg(unix)]
pub(crate) fn rename_unsupported(error: &std::io::Error) -> bool {
    use rename_errno::{EINVAL, ENOSYS, ENOTSUP, EOPNOTSUPP};
    // A list, not a `match`: ENOTSUP and EOPNOTSUPP are one value on Linux.
    error
        .raw_os_error()
        .is_some_and(|errno| [ENOTSUP, EOPNOTSUPP, EINVAL, ENOSYS].contains(&errno))
}
