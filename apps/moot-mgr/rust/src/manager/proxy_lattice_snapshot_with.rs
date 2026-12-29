use super::daemon_addr::daemon_addr;
use super::FdcFacts;

/// The raw lattice proxy response shape from the ARIA daemon's `/api/lattice`
/// endpoint. Code + count only — labels are resolved from the bundled FDC frame
/// here (not stored in the daemon's response).
#[derive(serde::Deserialize)]
struct DaemonLatticeAddress {
    code: String,
    count: i64,
}

/// The outer wrapper the daemon returns for `/api/lattice`.
#[derive(serde::Deserialize)]
struct DaemonLatticePayload {
    addresses: Vec<DaemonLatticeAddress>,
}

/// `proxy_lattice_snapshot` with the FDC facts that label each code supplied by the
/// caller: `MootManager::lattice_payload` passes its own, and unit tests pass a
/// stand-in that builds no FDC bundle.
pub(crate) fn proxy_lattice_snapshot_with(
    daemon_base: Option<&str>,
    fdc: &dyn FdcFacts,
) -> crate::api_payloads::LatticeSnapshotPayload {
    use crate::api_payloads::{LatticeAddressPayload, LatticeSnapshotPayload};

    // Degraded state, returned on any failure.
    let degraded = LatticeSnapshotPayload {
        addresses: vec![],
        pending: true,
    };

    let (host, port) = match daemon_addr(daemon_base) {
        Some(addr) => addr,
        None => return degraded,
    };
    let body = match crate::daemon_client::get(&host, port, "/api/lattice") {
        Some(b) => b,
        None => return degraded,
    };

    let daemon_payload: DaemonLatticePayload = match serde_json::from_slice(&body) {
        Ok(p) => p,
        Err(_) => return degraded,
    };

    let addresses: Vec<LatticeAddressPayload> = daemon_payload
        .addresses
        .into_iter()
        .map(|entry| LatticeAddressPayload {
            // FDC heading label from `fdc` (the bundled frame under `LatticeFdc`)
            // — never estate content. None for MDCC codes, unknown codes, or
            // when LatticeLib is unavailable.
            label: fdc.label(&entry.code),
            code: entry.code,
            count: entry.count,
        })
        .collect();

    LatticeSnapshotPayload {
        addresses,
        pending: false,
    }
}
