/// Best-effort: keep the resident host's memory — including decrypted estate
/// content held in RAM — out of the swap file. Non-fatal: when the memlock limit
/// can't be raised we lock only resident pages and never request `MCL_FUTURE`
/// (which could fail future allocations under a low `RLIMIT_MEMLOCK` and abort).
#[cfg(unix)]
pub(super) fn lock_memory_from_swap() {
    // SAFETY: setrlimit/mlockall are plain libc syscalls with no aliasing concerns.
    unsafe {
        let unlimited = libc::rlimit {
            rlim_cur: libc::RLIM_INFINITY,
            rlim_max: libc::RLIM_INFINITY,
        };
        let raised = libc::setrlimit(libc::RLIMIT_MEMLOCK, &unlimited) == 0;
        let flags = if raised {
            libc::MCL_CURRENT | libc::MCL_FUTURE
        } else {
            libc::MCL_CURRENT
        };
        if libc::mlockall(flags) != 0 {
            eprintln!(
                "moot-mgr: mlockall failed ({}); RAM swap-protection off \
                 (estate data is still encrypted at rest)",
                std::io::Error::last_os_error()
            );
        }
    }
}

#[cfg(not(unix))]
pub(super) fn lock_memory_from_swap() {
    // No-op off Unix. The process-wide lock is `mlockall`, which exists only on
    // Unix. This build makes no VirtualLock call, so swap is not locked here.
}
