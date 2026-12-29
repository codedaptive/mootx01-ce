//! `HttpReadApi`'s test-only control seam: install it, and report a served UDS connection.

use super::control_seam::ControlSeam;
use super::server::HttpReadApi;

#[cfg(test)]
impl HttpReadApi {
    /// Install the test-only control seam. Call before the API is wrapped in an `Arc`.
    pub(crate) fn with_control_seam(mut self, seam: ControlSeam) -> Self {
        self.control_seam = Some(seam);
        self
    }

    /// Report that the UDS accept loop has finished serving one connection. Called only
    /// from `control_channel`'s accept loop, and only under `cfg(test)`.
    pub(crate) fn note_control_served(&self) {
        if let Some(seam) = &self.control_seam {
            (seam.on_control_served)();
        }
    }
}
