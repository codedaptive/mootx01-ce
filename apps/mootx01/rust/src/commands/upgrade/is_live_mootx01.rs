/// Identity-verified liveness check of `pid`, which
/// `ResidentMarker::names_live_resident` makes after it has checked that the
/// marker carries a start token and names a positive pid other than this
/// process, and before it compares the start token. Per platform:
///
/// 1. The process is alive:
///    - Linux/macOS: `kill(pid, 0)` returns 0 (signallable) or EPERM
///      (live but owned by another user — the identity gate will reject it).
///    - Windows: `OpenProcess` with `PROCESS_QUERY_LIMITED_INFORMATION`
///      returns a handle only when a process holds the id.
/// 2. The executable image starts with "mootx01":
///    - Linux: `/proc/<pid>/comm` (kernel 15-char truncated executable name).
///    - macOS: `proc_pidpath(2)` (full executable path; last path component
///      checked against the prefix).
///    - Windows: `QueryFullProcessImageName` (post-v1; currently accepts
///      existence alone when the process is signallable).
///    - Unknown platforms: always return false.
pub(crate) fn is_live_mootx01(pid: i32) -> bool {
    #[cfg(target_os = "linux")]
    {
        // Existence gate: 0 = live; EPERM = live but owned by another user
        // (resident runs as the invoking user, so EPERM means a recycled PID
        // the identity gate will reject).
        let result = unsafe { libc::kill(pid, 0) };
        let exists = result == 0 || {
            let e = std::io::Error::last_os_error().raw_os_error();
            e == Some(libc::EPERM)
        };
        if !exists { return false }
        // Identity gate: /proc/<pid>/comm is the kernel's 15-char truncated
        // executable name. Missing = process exited between kill and read;
        // not starting with "mootx01" = recycled PID serving something else.
        match std::fs::read_to_string(format!("/proc/{pid}/comm")) {
            Ok(comm) => comm.trim_end().starts_with("mootx01"),
            Err(_) => false,
        }
    }
    #[cfg(target_os = "windows")]
    {
        // There is no kill in the MSVC CRT, so existence is asked directly:
        // OpenProcess returns a null handle when no process holds the id, and a
        // real handle when one does and the caller may query it. The handle is
        // closed immediately — this asks a question, it does not hold the
        // process open. Full QueryFullProcessImageName identity check is
        // post-v1.
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid as u32) };
        if handle.is_null() {
            return false;
        }
        unsafe { CloseHandle(handle) };
        true
    }
    #[cfg(target_os = "macos")]
    {
        // Existence gate: kill(pid, 0) returns 0 when the process exists and
        // the caller has access; EPERM means the process exists but is owned
        // by a different user (a recycled PID that the identity gate rejects).
        let result = unsafe { libc::kill(pid, 0) };
        let exists = result == 0 || {
            let e = std::io::Error::last_os_error().raw_os_error();
            e == Some(libc::EPERM)
        };
        if !exists { return false }
        // Identity gate: proc_pidpath gives the full executable path.
        // A return length of 0 means the process exited between kill and here.
        // A path whose last component does not start with "mootx01" means a
        // recycled PID running something else.
        let mut buf = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
        let len = unsafe {
            libc::proc_pidpath(
                pid,
                buf.as_mut_ptr() as *mut libc::c_void,
                buf.len() as u32,
            )
        };
        if len <= 0 { return false }
        let path_str = std::str::from_utf8(&buf[..len as usize]).unwrap_or("");
        let binary_name = path_str.rsplit('/').next().unwrap_or("");
        binary_name.starts_with("mootx01")
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        // Unknown platform: never claim the lock holder is live without an
        // identity source — a spurious skip is safer than a spurious quiesce.
        let _ = pid;
        false
    }
}
