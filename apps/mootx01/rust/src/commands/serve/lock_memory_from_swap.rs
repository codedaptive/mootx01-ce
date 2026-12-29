//! commands/serve/lock_memory_from_swap.rs — `lock_memory_from_swap`, the best-effort swap protection `run` applies (one body per platform).

/// Best-effort: keep the daemon's memory — including decrypted estate content
/// held in RAM during operations — out of the swap file. Non-fatal. The memlock
/// limit is raised to unlimited first; when that succeeds the call locks the
/// current and all future pages (`MCL_FUTURE`). When the limit cannot be raised
/// (insufficient privilege) it locks only the currently-resident pages and never
/// requests `MCL_FUTURE`, because future allocations under a low `RLIMIT_MEMLOCK`
/// would fail and could abort the process. This protects RAM only: what an estate
/// file holds on disk is set by that estate's own encryption posture, which this
/// call does not read or change.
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
                "mootx01: mlockall failed ({}); RAM swap-protection off",
                std::io::Error::last_os_error()
            );
        }
    }
}

#[cfg(not(unix))]
pub(super) fn lock_memory_from_swap() {
    // Windows: per-region VirtualLock only; not applied process-wide here.
}
