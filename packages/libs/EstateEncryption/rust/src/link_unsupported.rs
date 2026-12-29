//! Whether a publish error says the folder cannot hold a hard link.

use crate::link_errno;

/// Whether `error` says the publish could not make a hard link here, as opposed
/// to saying anything about the target name (the backup record's, or `db.key`
/// for `create_key_file_seamed`): `EPERM`, `EXDEV`, `ENOTSUP` or
/// `EOPNOTSUPP`. These are what a filesystem without hard links (FAT, exFAT, some
/// network and FUSE mounts) gives, and what a link across mounts gives. The raw
/// errno is read, not the error kind: `EPERM` and `EACCES` both decode to
/// `ErrorKind::PermissionDenied`, and `EPERM` is accepted while `EACCES` must not
/// be. `EEXIST` is deliberately not here: it answers "something is at the name",
/// and a rename would only repeat the question. `EACCES`, `EIO` and every other
/// errno are real failures the caller must see as they are. The two callers
/// answer differently: `write_backup_record_file_seamed` publishes with a
/// no-replace rename instead (`rename_no_replace`), which is atomic and refuses
/// an existing entry as the link does, and the key-file create
/// (`key_link_unsupported`)
/// refuses with no other route. Either way nothing is written in place. Unix
/// only: off unix the record write has no second route, and a failed link other
/// than `EEXIST` is returned as it is (`Io`), and `EEXIST` as `Exists`.
#[cfg(unix)]
pub(crate) fn link_unsupported(error: &std::io::Error) -> bool {
    use link_errno::{ENOTSUP, EOPNOTSUPP, EPERM, EXDEV};
    // A list, not a `match`: ENOTSUP and EOPNOTSUPP are one value on Linux, and a
    // pattern naming both would flag the repeat as unreachable.
    error
        .raw_os_error()
        .is_some_and(|errno| [EPERM, EXDEV, ENOTSUP, EOPNOTSUPP].contains(&errno))
}
