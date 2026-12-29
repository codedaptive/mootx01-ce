//! commands/serve/port_free.rs — `port_free`, the loopback probe-bind.

use std::net::TcpListener;

/// Probe-bind on loopback; free means we could bind. Racy by nature (the
/// port can be taken between probe and the runtime's real bind), in which
/// case the runtime's bind failure path exits 1 — acceptable for v1.
pub(super) fn port_free(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}
