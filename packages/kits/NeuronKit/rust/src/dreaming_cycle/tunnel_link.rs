// dreaming_cycle/tunnel_link.rs
//
// The `TunnelLink` struct.

/// Identity-free projection of a tunnel: its two drawer endpoints. A
/// room-level tunnel has `None` endpoints and cannot duplicate a drawer-pair
/// candidate.
#[derive(Clone, Debug, PartialEq)]
pub struct TunnelLink {
    pub source_drawer_id: Option<String>,
    pub target_drawer_id: Option<String>,
}
