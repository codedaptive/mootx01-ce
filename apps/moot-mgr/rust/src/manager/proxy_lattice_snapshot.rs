use super::{proxy_lattice_snapshot_with, LatticeFdc};

/// Proxy `GET {base}/api/lattice` from the ARIA daemon and annotate with FDC
/// labels. Returns a pending payload (`addresses: []`, `pending: true`) on any failure.
///
/// `Some(daemon_base)` selects that base without fallback; `None` uses
/// `daemon_client::resolved_addr()` per call. Labels come from `LatticeFdc`.
/// `MootManager::lattice_payload` runs the same proxy with the manager's FDC facts
/// (`proxy_lattice_snapshot_with`); proxy tests call this directly without starting
/// a manager.
pub fn proxy_lattice_snapshot(daemon_base: Option<&str>) -> crate::api_payloads::LatticeSnapshotPayload {
    proxy_lattice_snapshot_with(daemon_base, &LatticeFdc)
}
