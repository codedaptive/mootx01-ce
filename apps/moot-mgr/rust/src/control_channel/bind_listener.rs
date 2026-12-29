//! `bind_listener`: the platform listener (Unix socket, or Windows named pipe and its name).

use interprocess::local_socket::Listener;
#[cfg(windows)]
use interprocess::local_socket::prelude::*;
#[cfg(windows)]
use interprocess::local_socket::ListenerOptions;

#[cfg(unix)]
use super::libc_uds_ops::LibcUdsOps;
#[cfg(unix)]
use super::listen_unix::listen_unix;

/// Bind the gated control-channel listener for this platform.
///
/// Unix: a filesystem Unix-domain socket at `socket_path`, bound, chmod'd 0600,
/// then listening — the owner-only permission bits ARE the access gate. The path
/// exists at its bind-time mode until chmod, but the socket is not listening yet.
/// Windows: a named pipe whose name is derived from `socket_path`, carrying the
/// default DACL, which admits the owner and the Administrators group. A browser
/// can speak neither, by construction.
pub(super) fn bind_listener(socket_path: &str) -> std::io::Result<Listener> {
    #[cfg(unix)]
    {
        // Bind, chmod 0600, then listen and wrap the fd. The path exists at its
        // bind-time mode until chmod, but connects are refused while the socket
        // is not listening. The owner-only bits gate connections once it listens.
        let fd = listen_unix(&LibcUdsOps, socket_path)?;
        Ok(Listener::from(
            interprocess::os::unix::uds_local_socket::Listener::from(
                std::os::unix::net::UnixListener::from(fd),
            ),
        ))
    }
    #[cfg(windows)]
    {
        use interprocess::local_socket::GenericNamespaced;
        let pipe = windows_pipe_name(socket_path);
        let name = pipe.to_ns_name::<GenericNamespaced>()?;
        // Windows access gate: `interprocess` v2 creates the named pipe with the
        // calling process's default DACL (Windows default), which restricts access
        // to the pipe owner and members of the Administrators group. This is the
        // Windows counterpart of the Unix 0600 chmod: the DACL gates every
        // connection, so a user who is neither the owner nor an administrator is
        // refused.
        //
        // Explicit DACL control (e.g. restricting to exactly the creating SID with
        // no Administrators inheritance) would need a direct `CreateNamedPipeW`
        // call with a custom SECURITY_ATTRIBUTES. `windows-sys` is already a
        // dependency for Windows targets (`[target.'cfg(windows)'.dependencies]`
        // in Cargo.toml, with `Win32_Security` enabled), so that call adds no new
        // crate. The `interprocess` v2 API does not expose DACL configuration
        // through `ListenerOptions`, so this build keeps the default DACL. The
        // default DACL is the correct hardening posture for the local manager: it
        // excludes unprivileged local users, which is the threat model.
        // Administrator-level access is expected to have equivalent privilege to
        // the moot-mgr process itself.
        ListenerOptions::new().name(name).create_sync()
    }
}

/// Derive a stable Windows named-pipe identifier from the control-socket path.
/// Named pipes are not filesystem objects, so the per-data-dir control-socket
/// PATH is folded (FNV-1a) into a flat-namespace name: distinct data dirs get
/// distinct pipes; the same data dir always maps to the same pipe.
#[cfg(windows)]
fn windows_pipe_name(socket_path: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in socket_path.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("mootx01-mgr-{h:016x}.sock")
}
