// dreaming_cycle/dreaming_tunnel_item.rs
//
// The `DreamingTunnelItem` struct.

/// Full tunnel projection for OMEGA — includes ID (for retire call) and the
/// two drawer endpoints (for reinforcement check). Read from the dreamed-active
/// tunnel list. Only used by `run_omega_cycle` and its test fakes.
#[derive(Clone, Debug, PartialEq)]
pub struct DreamingTunnelItem {
    /// The tunnel's persistent identifier (used to call `retire_tunnel`).
    pub id: String,
    /// Source drawer endpoint (drawer-scoped tunnel).
    pub source_drawer_id: String,
    /// Target drawer endpoint (drawer-scoped tunnel).
    pub target_drawer_id: String,
}
