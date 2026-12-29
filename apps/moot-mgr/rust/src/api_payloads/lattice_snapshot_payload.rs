//! `LatticeSnapshotPayload`: the GET /api/lattice reply.

use serde::{Deserialize, Serialize};

use super::lattice_address_payload::LatticeAddressPayload;

/// The lattice address snapshot returned by `GET /api/lattice`.
///
/// The Rust host proxies the live ARIA daemon's `/api/lattice` endpoint through
/// `daemon_client` and returns live addresses with `pending: false` on success.
/// The degraded state — empty address list with `pending: true` — is the fallback
/// returned on connection failure, HTTP error, or decode error. See
/// `manager/moot_manager_lattice_payload.rs::lattice_payload` / `manager/proxy_lattice_snapshot.rs`.
///
/// CONTENT-SAFETY INVARIANT: classification metadata and counts only — never
/// estate content or rung text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LatticeSnapshotPayload {
    /// Active lattice addresses, sorted by count descending when live data is
    /// available. Empty in the honest degraded state (`pending: true`).
    pub addresses: Vec<LatticeAddressPayload>,
    /// True when ARIA_MCP was unreachable and the address list is empty.
    pub pending: bool,
}
