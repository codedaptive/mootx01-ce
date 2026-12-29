use super::{proxy_lattice_snapshot_with, MootManager};

impl MootManager {
    // MARK: - Lattice snapshot (GET /api/lattice)

    /// Build the `GET /api/lattice` payload: active lattice addresses with FDC
    /// heading labels, proxied from the ARIA daemon.
    ///
    /// Proxies the daemon's `GET /api/lattice` endpoint (which groups
    /// non-tombstoned drawers by their UDC code and returns code + count pairs).
    /// Each code is annotated with its FDC heading label from the bundled frame
    /// via the manager's `LatticeFdc`. On any failure — daemon unreachable, timeout,
    /// non-200, decode error — returns `{addresses:[], pending:true}`.
    ///
    /// CONTENT-SAFETY INVARIANT: only classification codes, FDC heading labels
    /// (bundled taxonomy, NOT estate content), and integer counts cross this
    /// surface.
    pub fn lattice_payload(&self) -> crate::api_payloads::LatticeSnapshotPayload {
        proxy_lattice_snapshot_with(self.daemon_base.as_deref(), self.fdc.as_ref())
    }
}
