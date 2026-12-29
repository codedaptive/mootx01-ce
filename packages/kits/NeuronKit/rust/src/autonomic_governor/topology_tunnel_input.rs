// autonomic_governor/topology_tunnel_input.rs
//
// The `topology_tunnel_input` function.

use super::tunnel_kind_spelling::tunnel_kind_spelling;
use super::tunnel_lifecycle_spelling::tunnel_lifecycle_spelling;
use super::tunnel_strength_spelling::tunnel_strength_spelling;
use super::sensitivity_spelling::sensitivity_spelling;
use super::tunnel_sensitivity_read_up::tunnel_sensitivity_read_up;

/// One tunnel row as a topology descriptor carrying its wire attributes.
pub(super) fn topology_tunnel_input(
    tunnel: &locus_kit::tunnel::Tunnel,
) -> crate::topology_analysis::TopologyTunnelInput {
    crate::topology_analysis::TopologyTunnelInput {
        source_drawer_id: tunnel.source_drawer_id.clone(),
        target_drawer_id: tunnel.target_drawer_id.clone(),
        filed_at: tunnel.filed_at,
        tombstoned_at: tunnel.tombstoned_at,
        kind: Some(tunnel_kind_spelling(tunnel.kind).to_owned()),
        lifecycle: Some(tunnel_lifecycle_spelling(tunnel.lifecycle()).to_owned()),
        strength: Some(tunnel_strength_spelling(tunnel.strength()).to_owned()),
        contested: tunnel.is_contested(),
        retired: tunnel.is_retired(),
        endorsed: tunnel.is_endorsed(),
        sensitivity: Some(sensitivity_spelling(tunnel_sensitivity_read_up(tunnel)).to_owned()),
    }
}
