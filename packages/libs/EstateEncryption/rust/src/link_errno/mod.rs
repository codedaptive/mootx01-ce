//! The errno values of the four ways a hard link can fail because the folder's
//! filesystem or the process cannot make one. `write_backup_record_file_seamed`
//! answers them with a no-replace rename (`rename_no_replace`), which is atomic
//! too; `create_key_file_seamed` refuses on them, with no other route, because
//! a key file is only ever written atomically. Declared in this folder's files
//! because the crate takes no `libc` dependency. The values are the platforms' ABI constants: `EPERM` (1)
//! and `EXDEV` (18) agree on Darwin and Linux. `ENOTSUP` and `EOPNOTSUPP` differ
//! on Darwin (`<sys/errno.h>`: 45 and 102) and are one value on Linux
//! (`asm-generic/errno.h`: 95, the same on x86_64 and arm64), so the four names
//! hold a repeated value there; `link_unsupported` therefore tests membership in
//! a list of the four rather than matching one pattern per name. A unix target
//! outside these fails to compile here rather than guessing a number.

mod enotsup;
mod eopnotsupp;
mod eperm;
mod exdev;

pub use enotsup::ENOTSUP;
pub use eopnotsupp::EOPNOTSUPP;
pub use eperm::EPERM;
pub use exdev::EXDEV;

#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux")))]
compile_error!("estate-encryption: declare ENOTSUP and EOPNOTSUPP for this unix target");
