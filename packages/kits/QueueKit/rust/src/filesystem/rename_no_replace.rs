// rename_no_replace: the native no-replace rename; `unsafe` only for the renamex_np / renameat2 FFI call, which std does not expose.

use std::path::Path;

/// Publish with a native no-replace rename, never link + unlink: two drainers
/// could each link new/X into their own claim/<token>-X and both win, breaking
/// I-3's exclusive claim. EINVAL/ENOTSUP on a filesystem without no-replace
/// support fails closed; there is no fallback to a replacing rename.
pub(super) fn rename_no_replace(src: &Path, dst: &Path) -> std::io::Result<()> {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        use std::ffi::CString;
        use std::os::raw::{c_char, c_int, c_uint};
        use std::os::unix::ffi::OsStrExt;

        let src = CString::new(src.as_os_str().as_bytes())
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
        let dst = CString::new(dst.as_os_str().as_bytes())
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;

        #[cfg(target_os = "macos")]
        let result = {
            unsafe extern "C" {
                fn renamex_np(src: *const c_char, dst: *const c_char, flags: c_uint) -> c_int;
            }
            // Darwin's RENAME_EXCL refuses an existing destination atomically.
            const RENAME_EXCL: c_uint = 0x4;
            // SAFETY: both C strings are NUL-terminated and live through the call.
            unsafe { renamex_np(src.as_ptr(), dst.as_ptr(), RENAME_EXCL) }
        };
        #[cfg(target_os = "linux")]
        let result = {
            unsafe extern "C" {
                fn renameat2(
                    src_dir: c_int, src: *const c_char,
                    dst_dir: c_int, dst: *const c_char, flags: c_uint,
                ) -> c_int;
            }
            // Linux's libc ABI (glibc 2.28+): resolve paths from the current
            // directory and atomically refuse an existing destination.
            const AT_FDCWD: c_int = -100;
            const RENAME_NOREPLACE: c_uint = 1;
            // SAFETY: both C strings are NUL-terminated and live through the call.
            unsafe {
                renameat2(AT_FDCWD, src.as_ptr(), AT_FDCWD, dst.as_ptr(), RENAME_NOREPLACE)
            }
        };
        if result == 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = (src, dst);
        // Unsupported platforms must not silently permit replacement.
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "no-replace rename requires macOS or Linux",
        ))
    }
}
