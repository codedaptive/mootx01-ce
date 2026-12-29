// unsafe: fcntl(F_SETNOSIGPIPE) on the child's stdin, which std has no call for.
use std::process::ChildStdin;

/// The child's stdin raises no SIGPIPE in this process. A frame written to a
/// child that has died, or closed its stdin, must fail with EPIPE, a typed
/// error, not raise SIGPIPE, whose default action would kill the parent this
/// child exists to protect. Rust's runtime already ignores SIGPIPE in a Rust
/// `main`; macOS also marks the descriptor (`F_SETNOSIGPIPE`), so the write
/// cannot signal even in a host that restored the default action.
pub(super) fn no_sigpipe(stdin: &ChildStdin) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::io::AsRawFd;
        // <sys/fcntl.h>'s F_SETNOSIGPIPE on Darwin; the libc crate does not export it.
        const F_SETNOSIGPIPE: libc::c_int = 73;
        // SAFETY: fcntl on a descriptor this process owns, with an integer argument.
        if unsafe { libc::fcntl(stdin.as_raw_fd(), F_SETNOSIGPIPE, 1) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = stdin;
    Ok(())
}
