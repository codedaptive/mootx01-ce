// dreaming_cycle/dream_tunnel_pair.rs
//
// The `DreamTunnelPair` struct.

/// One REM-ALPHA pair that cleared the § 12.5 gate, sent to the sink's
/// `write_dreamed_tunnels`. `source_drawer_id` is the canonical smaller
/// endpoint (`EmittedCandidate::endpoint_a`), `target_drawer_id` the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DreamTunnelPair {
    pub source_drawer_id: String,
    pub target_drawer_id: String,
}
