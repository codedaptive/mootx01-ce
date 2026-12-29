//! `EstateCoordinator::serve_transport`: The serving transport for `handle`, `Stdio` unless the
//! resident runtime declared itself.

use super::*;

impl EstateCoordinator {
    /// The serving transport for `handle`, `Stdio` unless the resident
    /// runtime declared itself.
    pub fn serve_transport(&self, handle: &EstateHandle) -> ServeTransport {
        self.serve_transports.borrow().get(handle).copied().unwrap_or(ServeTransport::Stdio)
    }
}
