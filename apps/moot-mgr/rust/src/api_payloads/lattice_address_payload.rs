//! `LatticeAddressPayload`: one active lattice address (GET /api/lattice).

use serde::{Deserialize, Serialize};

// MARK: - LatticeSnapshotPayload (GET /api/lattice)

/// One active lattice address and its drawer count.
///
/// CONTENT-SAFETY INVARIANT: only classification codes (decimal strings from the
/// FDC/MDCC taxonomy), bundled heading labels, and counts cross this surface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LatticeAddressPayload {
    /// The UDC/MDCC classification code, e.g. "540", "006.6".
    pub code: String,
    /// The FDC frame heading label for this code, or null when not in the
    /// bundled frame or when LatticeLib is unavailable.
    pub label: Option<String>,
    /// Number of live (non-tombstoned) drawers anchored to this code.
    pub count: i64,
}
