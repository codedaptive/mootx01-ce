//! The no-replace rename the backup record write falls back to.

use std::path::Path;

/// The production no-replace rename for `write_backup_record_file_seamed`: move
/// `from` to `to` atomically, failing with `EEXIST` (`AlreadyExists`) when any
/// entry, a dangling link included, is at `to`, and never replacing or
/// following it.
/// Reached only after the hard link failed with an errno `link_unsupported`
/// accepts. A path holding an interior NUL cannot be passed to the kernel and
/// is an `InvalidInput` error, a failed write.
///
/// - macOS and iOS: `renamex_np(from, to, RENAME_EXCL)` (`<stdio.h>`,
///   macOS 10.12, iOS 10; `RENAME_EXCL` is 0x4). A volume without exclusive
///   rename gives `ENOTSUP`. This is the call Swift's production rename makes.
/// - Linux x86_64 and arm64: `renameat2(AT_FDCWD, from, AT_FDCWD, to,
///   RENAME_NOREPLACE)` through `syscall(2)` (number 316 on x86_64, 276 on
///   arm64; `AT_FDCWD` is -100, `RENAME_NOREPLACE` 1). The raw syscall rather
///   than glibc's `renameat2` wrapper, which only glibc 2.28 and later export:
///   `syscall` is in every Linux libc, and a kernel older than 3.15 answers
///   `ENOSYS`, which `rename_unsupported` reads as a refusal. A filesystem
///   without the flag answers `EINVAL`.
/// - Any other unix target fails to compile rather than guessing a call.
///
/// The functions are declared locally because the crate takes no `libc`
/// dependency.
#[cfg(unix)]
pub fn rename_no_replace(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt as _;
    let c_path = |path: &Path| {
        std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "the path holds a NUL byte and cannot be renamed",
            )
        })
    };
    let from = c_path(from)?;
    let to = c_path(to)?;

    #[cfg(any(target_os = "macos", target_os = "ios"))]
    let status = {
        extern "C" {
            fn renamex_np(from: *const std::ffi::c_char, to: *const std::ffi::c_char, flags: u32)
                -> i32;
        }
        /// `RENAME_EXCL` in Darwin's `<stdio.h>`.
        const RENAME_EXCL: u32 = 0x0000_0004;
        // SAFETY: both pointers come from `CString`s that live to the end of this
        // block, so they are valid NUL-terminated strings for the whole call; the
        // call reads them and keeps neither.
        unsafe { renamex_np(from.as_ptr(), to.as_ptr(), RENAME_EXCL) }
    };

    #[cfg(target_os = "linux")]
    let status = {
        extern "C" {
            fn syscall(number: std::ffi::c_long, ...) -> std::ffi::c_long;
        }
        #[cfg(target_arch = "x86_64")]
        const SYS_RENAMEAT2: std::ffi::c_long = 316;
        #[cfg(target_arch = "aarch64")]
        const SYS_RENAMEAT2: std::ffi::c_long = 276;
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        compile_error!("estate-encryption: declare the renameat2 syscall number for this Linux target");
        const AT_FDCWD: std::ffi::c_long = -100;
        const RENAME_NOREPLACE: std::ffi::c_long = 1;
        // SAFETY: both pointers come from `CString`s that live to the end of this
        // block, so they are valid NUL-terminated strings for the whole call.
        // Every variadic argument is passed as a full `c_long` (or a pointer),
        // the width `syscall` reads each one at, so no register holds stale
        // upper bits.
        unsafe {
            syscall(SYS_RENAMEAT2, AT_FDCWD, from.as_ptr(), AT_FDCWD, to.as_ptr(), RENAME_NOREPLACE)
        }
    };

    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux")))]
    compile_error!("estate-encryption: declare a no-replace rename for this unix target");

    if status != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Off unix the no-replace rename is never reached:
/// `write_backup_record_file_seamed` turns to it only on a link error
/// `link_unsupported` accepts, and that predicate is unix-only. It exists so
/// `write_backup_record` passes the same
/// seams on every target, and it answers `Unsupported` without touching either
/// path, should that ever change.
#[cfg(not(unix))]
pub fn rename_no_replace(_from: &Path, _to: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "no no-replace rename is wired for this platform",
    ))
}
