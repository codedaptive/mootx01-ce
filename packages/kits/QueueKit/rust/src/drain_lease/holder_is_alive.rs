// holder_is_alive: lease-holder liveness; `unsafe` only for the `kill(pid, 0)` FFI call, which avoids a libc dependency and a fork.

/// Whether `owner` (`pid-<pid>-<token>`) counts as alive for lease checks.
/// A false result makes a fresh lease eligible for takeover without waiting for
/// its TTL. Missing, unparsable or out-of-range `i32` pids count as alive.
/// Linux checks whether `/proc/<pid>` exists; an inaccessible or missing path
/// counts as dead. Other Unix targets call `kill(pid, 0)` without delivering a
/// signal: success or EPERM counts as alive; any other failure counts as dead.
/// On non-Unix targets every holder counts as alive.
pub fn holder_is_alive(owner: &str) -> bool {
    let mut parts = owner.splitn(3, '-');
    let Some("pid") = parts.next() else { return true };
    let Some(pid) = parts.next().and_then(|p| p.parse::<i32>().ok()) else { return true };
    if cfg!(target_os = "linux") {
        return std::path::Path::new(&format!("/proc/{pid}")).exists();
    }
    #[cfg(unix)]
    {
        unsafe extern "C" {
            fn kill(pid: i32, sig: i32) -> i32;
        }
        // EPERM is 1 on macOS and Linux.
        const EPERM: i32 = 1;
        // SAFETY: signal 0 only checks existence and permission, delivers nothing and takes no pointers.
        if unsafe { kill(pid, 0) } == 0 {
            return true;
        }
        std::io::Error::last_os_error().raw_os_error() == Some(EPERM)
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        true
    }
}
