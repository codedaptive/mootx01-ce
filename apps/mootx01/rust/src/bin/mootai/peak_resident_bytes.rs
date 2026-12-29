//! `peak_resident_bytes`: this process's peak resident memory, one variant per
//! platform (Unix, Windows through `windows_process`, and none elsewhere).

/// This process's peak resident memory (`getrusage`; bytes on macOS, kilobytes on Linux).
#[cfg(unix)]
pub(super) fn peak_resident_bytes() -> Option<i64> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    // SAFETY: getrusage writes a whole rusage into the pointer it is given.
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) } != 0 { return None; }
    // SAFETY: the successful getrusage call initialized usage.
    let max = unsafe { usage.assume_init() }.ru_maxrss as i64;
    Some(if cfg!(target_os = "macos") { max } else { max * 1024 })
}

#[cfg(windows)]
pub(super) use super::windows_process::peak_resident_bytes;

/// No peak resident memory source is available outside Unix and Windows.
#[cfg(not(any(unix, windows)))]
pub(super) fn peak_resident_bytes() -> Option<i64> { None }
