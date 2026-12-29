// unsafe: proc_pidinfo is the kernel's only report of another process's resident size on macOS.

/// The resident bytes of process `pid`, as the kernel reports them; `None`
/// where it does not (or the process has gone). macOS: `proc_pidinfo`'s task
/// info; Linux: `VmRSS` of `/proc/<pid>/status`.
pub(super) fn resident_bytes_of(pid: u32) -> Option<i64> {
    #[cfg(target_os = "macos")]
    {
        #[link(name = "proc")]
        extern "C" { fn proc_pidinfo(pid: i32, flavor: i32, arg: u64, buffer: *mut std::ffi::c_void, size: i32) -> i32; }
        // macOS proc_taskinfo (flavor 4, PROC_PIDTASKINFO): six u64 values followed by twelve i32s; the
        // second u64 is pti_resident_size.
        let mut info = [0u64; 12];
        let size = std::mem::size_of_val(&info) as i32;
        // SAFETY: `info` is a writable buffer of exactly `size` bytes, which is what proc_pidinfo may fill.
        let read = unsafe { proc_pidinfo(pid as i32, 4, 0, info.as_mut_ptr().cast(), size) };
        return (read == size).then(|| i64::try_from(info[1]).ok()).flatten();
    }
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
        let kb: i64 = status.lines().find_map(|line| line.strip_prefix("VmRSS:"))?
            .split_whitespace().next()?.parse().ok()?;
        return kb.checked_mul(1024);
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = pid;
        None
    }
}
