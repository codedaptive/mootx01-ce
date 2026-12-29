//! One REM-ALPHA co-recall pair handed to the dream sink.

use uuid::Uuid;

use super::DreamGateVerdict;

/// One REM-ALPHA co-recall pair handed to the dream sink.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DreamedTunnelCandidate {
    /// One endpoint drawer; it becomes the source of a created tunnel. The
    /// pair is unordered: a tunnel in either direction is the pair's tunnel.
    pub source_drawer_id: String,
    /// The other endpoint drawer; the target of a created tunnel.
    pub target_drawer_id: String,
    /// The daemon's § 12.5 decision for this pair.
    pub gate: DreamGateVerdict,
    /// UUID of the tunnel row a create writes in uppercase hyphenated form;
    /// unused by every other outcome. The caller supplies it so the sink stays deterministic.
    pub new_tunnel_id: Uuid,
}
