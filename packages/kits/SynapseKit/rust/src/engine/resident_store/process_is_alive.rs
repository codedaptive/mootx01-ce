//! `process_is_alive`: whether a process id names a live process. The unix and
//! Windows probes call the OS through `unsafe` FFI; each call carries its
//! SAFETY note.

// ── Process probe ─────────────────────────────────────────────────────────

/// Probe `pid` for `discard_stale_temp`. A PID beyond `i32::MAX` or an
/// `EPERM` result counts as alive; other failed `kill` calls count as dead.
#[cfg(unix)]
pub(super) fn process_is_alive(pid: u32) -> bool {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    // EPERM is 1 on macOS and Linux: the process exists but is not ours.
    const EPERM: i32 = 1;
    let Ok(pid) = i32::try_from(pid) else { return true };
    // SAFETY: signal 0 only checks that the process exists and may be
    // signalled; it delivers nothing and takes no pointers. `pid` is positive,
    // so it never names a process group.
    if unsafe { kill(pid, 0) } == 0 {
        return true;
    }
    std::io::Error::last_os_error().raw_os_error() == Some(EPERM)
}

/// Windows: open the process for a limited query and read its exit code.
/// A true keeps a temp and a false deletes it, so doubt answers alive. The
/// process counts as dead only when OpenProcess fails with
/// ERROR_INVALID_PARAMETER (87), its answer for a pid with no process, or
/// when the exit code read is not STILL_ACTIVE. Any other OpenProcess
/// failure, access denied included, and a failed exit-code query count as
/// alive.
#[cfg(windows)]
pub(super) fn process_is_alive(pid: u32) -> bool {
    use std::ffi::c_void;
    #[allow(non_snake_case)]
    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> *mut c_void;
        fn GetExitCodeProcess(hProcess: *mut c_void, lpExitCode: *mut u32) -> i32;
        fn CloseHandle(hObject: *mut c_void) -> i32;
    }
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const STILL_ACTIVE: u32 = 259;
    const ERROR_INVALID_PARAMETER: i32 = 87;
    // SAFETY: OpenProcess takes only integers and returns a handle or null.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        // Only "no such process" is proof of death; every other failure keeps the temp.
        return std::io::Error::last_os_error().raw_os_error() != Some(ERROR_INVALID_PARAMETER);
    }
    let mut code: u32 = 0;
    // SAFETY: `handle` is the open, non-null handle from OpenProcess and
    // `code` is a live, writable u32 for the duration of the call.
    let queried = unsafe { GetExitCodeProcess(handle, &mut code) };
    // SAFETY: `handle` is open and closed exactly once, here.
    if unsafe { CloseHandle(handle) } == 0 {
        // A failed close leaks one handle and changes nothing about the
        // exit code already read, so the answer below stands.
    }
    // A failed query counts as alive; a process still running reports
    // STILL_ACTIVE as its exit code.
    queried == 0 || code == STILL_ACTIVE
}

/// Targets with no probe: every writer counts as alive, so no temp named
/// for a pid is ever deleted there.
#[cfg(not(any(unix, windows)))]
pub(super) fn process_is_alive(_pid: u32) -> bool {
    true
}
