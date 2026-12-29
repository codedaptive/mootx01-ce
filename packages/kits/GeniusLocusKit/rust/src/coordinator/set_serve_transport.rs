//! `EstateCoordinator::set_serve_transport`: Declare the serving transport for an open `handle`;
//! the resident runtime sets `Resident` when it starts.

use super::*;

impl EstateCoordinator {
    /// Declare the serving transport for `handle`; the resident runtime sets
    /// `Resident` when it starts. A stale handle (closed or never opened)
    /// stores nothing, so `serve_transport` answers its default `Stdio` for it.
    pub fn set_serve_transport(&self, handle: &EstateHandle, transport: ServeTransport) {
        if self.estate_for(handle).is_err() { return; }
        self.serve_transports.borrow_mut().insert(*handle, transport);
    }
}
