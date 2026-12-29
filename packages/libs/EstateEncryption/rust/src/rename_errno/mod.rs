//! The errno values with which `rename_no_replace` says the folder's filesystem
//! or the kernel cannot rename without replacing, which
//! `write_backup_record_file_seamed` refuses on
//! (`BackupFileError::NoAtomicPublish`). `ENOTSUP` and `EOPNOTSUPP`: Darwin's
//! `renamex_np` gives one of them for a volume without `RENAME_EXCL`.
//! `EINVAL`: Linux `renameat2` gives it for a filesystem without
//! `RENAME_NOREPLACE`. `ENOSYS`: a Linux kernel older than 3.15 has no
//! `renameat2`. `EINVAL` and `ENOSYS` are declared in this folder's files because the crate takes no `libc` dependency; the
//! values are the platforms' ABI constants. `ENOTSUP` and `EOPNOTSUPP` are
//! `link_errno`'s (45 and 102 on Darwin, both 95 on Linux). `EINVAL` is 22 on
//! both. `ENOSYS` differs: 78 on Darwin (`<sys/errno.h>`), 38 on Linux
//! (`asm-generic/errno.h`, x86_64 and arm64 alike). A unix target outside these
//! fails to compile rather than guessing a number.

pub use super::link_errno::{ENOTSUP, EOPNOTSUPP};

mod einval;
mod enosys;

pub use einval::EINVAL;
pub use enosys::ENOSYS;
