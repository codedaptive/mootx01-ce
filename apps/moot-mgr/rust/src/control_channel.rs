// control_channel.rs — gated local IPC control channel for privileged verbs.
//
// ============================ SECURITY BOUNDARY =============================
// Local IPC is the preferred channel for privileged state changes (monitoring
// on/off, set retention, estate provision/lifecycle); a browser cannot speak it
// (MOOT_MGR_SPEC §15, Local control channel). The same verbs are also served
// over loopback HTTP, behind the request gate and a bearer token
// (MOOT_MGR_SPEC §14, HTTP control plane). The local access gates are:
//
//   * Unix (Linux/macOS): a filesystem Unix-domain socket, bound, chmod'd to 0600
//     (owner-only read/write), and only then listening. The permission bits ARE
//     the access gate — the OS checks the connecting process's credentials against
//     them. No token needed. Between bind and chmod the path exists at its bind-time
//     mode, but connects are refused because the socket is not listening. Setup calls
//     listen only after chmod succeeds (see `bind_listener`).
//   * Windows: a named pipe carrying the default DACL, which admits the pipe owner
//     and the Administrators group. The DACL is the equivalent gate; the pipe is
//     not on the filesystem, so its name is derived from the control-socket path
//     (see `windows_pipe_name`).
//
// The protocol is line-oriented and tiny: a client connects, writes ONE control
// path optionally followed by a tab and a JSON body, terminated by a newline;
// the server applies the verb and writes back the JSON ControlResponse. The
// verbs are the SAME control paths the HTTP control surface uses, dispatched
// through the shared `HttpReadApi::apply_control` so both surfaces have identical
// semantics.
//
//   request : "/api/control/monitoring/on\n"
//   request : "/api/control/retention\t{\"seconds\":3600}\n"
//   response: "{\"detail\":\"...\",\"ok\":true}\n"
// ===========================================================================
//
// Implementation: Unix builds the socket through libc behind the UdsOps seam;
// interprocess wraps the listening fd. Windows uses an interprocess named pipe.
// Unsafe code initializes the Unix socket address and calls libc with valid
// pointers and owned or borrowed fds; each new fd is owned before further calls.
// The single accept thread gives each request a 2 s total read budget.
// Unix re-arms a receive timeout with the remaining budget before each read and
// closes an expired stream. A refused re-arm (Darwin refuses it on a socket the
// client has fully closed) switches to nonblocking reads, so a line already
// buffered is still read and no read waits past the budget.
// Windows reads on a worker thread: at expiry the accept thread sends no reply
// and serves the next client. The expired worker keeps the pipe instance and its
// blocked reader thread until that read ends: the client disconnects, finishes its
// line, overruns the 64 KiB cap, or the read errors. Then it drops the pipe without
// replying. Nothing caps how many expired workers can accumulate; each holds one
// thread and one pipe instance.
//
// Layout: this file holds `ControlChannel` and declares the pieces under
// `control_channel/` (the request-line cap, `MAX_REQUEST_BYTES`, is `max_request_bytes.rs`);
// its impls are `lifecycle.rs` and `accept_hook.rs`.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use crate::http_read_api::HttpReadApi;

#[cfg(all(test, unix))]
mod accept_hook;
mod bind_listener;
#[cfg(unix)]
mod libc_uds_ops;
mod lifecycle;
#[cfg(unix)]
mod listen_unix;
mod max_request_bytes;
mod read_capped_line;
#[cfg(unix)]
mod read_deadline;
#[cfg(unix)]
mod read_line;
#[cfg(any(windows, test))]
mod read_line_with_deadline;
mod serve;
#[cfg(unix)]
mod stream_read_deadline;
#[cfg(unix)]
mod uds_ops;
#[cfg(test)]
mod tests;

/// The gated control channel. One instance per resident host.
pub struct ControlChannel {
    /// The API whose `apply_control` implements the verbs (shared with the HTTP
    /// control surface so both behave identically).
    api: Arc<HttpReadApi>,
    /// On Unix, the filesystem path of the Unix-domain socket. `start()` attempts
    /// to unlink an existing file before binding so a stale socket does not block it.
    /// On Windows, the seed from which the named-pipe identifier is derived.
    socket_path: String,
    running: Arc<AtomicBool>,
    accept_thread: Mutex<Option<JoinHandle<()>>>,
    /// Test-only: run by the accept thread after `accept` returns Ok and before `serve`.
    /// `running` is checked before each accept. `start` moves a clone of this Arc into the thread.
    #[cfg(test)]
    accept_hook: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}
