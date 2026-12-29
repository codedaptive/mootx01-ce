// autonomic_governor/topology_inputs_token_impl.rs
//
// Inherent impl of `TopologyInputsToken`.

use super::TopologyInputsToken;
use super::tunnel_kind_spelling::tunnel_kind_spelling;
use super::tunnel_lifecycle_spelling::tunnel_lifecycle_spelling;
use super::tunnel_strength_spelling::tunnel_strength_spelling;
use super::sensitivity_spelling::sensitivity_spelling;
use super::tunnel_sensitivity_read_up::tunnel_sensitivity_read_up;
use super::topology_drawer_sensitivity::topology_drawer_sensitivity;
use super::topology_drawer_dead::topology_drawer_dead;
use super::drawer_trust_spelling::drawer_trust_spelling;
use super::drawer_state_spelling::drawer_state_spelling;
use super::drawer_confidence_spelling::drawer_confidence_spelling;
use genius_locus_kit::coordinator::{EstateNodeTree, EstateTreeNodeKind};

/// The snapshot's live rule (wing, room and chest-group counts all from
/// `topology_drawer_dead`): a fingerprint stored under another rule never
/// matches, so that estate's topology is recomputed once.
const TOPOLOGY_LIVE_RULE: &str = "lr1";

impl TopologyInputsToken {
    pub(super) fn new(
        drawers: &[locus_kit::drawer::Drawer],
        tunnels: &[locus_kit::tunnel::Tunnel],
        facts: &[locus_kit::kg_fact::KGFact],
        tree: &EstateNodeTree,
    ) -> Self {
        let dead_drawer_count = drawers.iter().filter(|d| topology_drawer_dead(d)).count();
        let dead_tunnel_count = tunnels.iter().filter(|t| t.tombstoned_at.is_some()).count();
        let max_filed_at = drawers.iter().map(|d| d.filed_at)
            .chain(tunnels.iter().map(|t| t.filed_at))
            .max();
        let max_event_time = drawers.iter().map(|d| d.event_time).max();
        let field = |value: &str| format!("{}:{value}", value.len());
        let mut records = Vec::with_capacity(drawers.len() + tunnels.len() + facts.len() + tree.nodes.len());
        for d in drawers {
            records.push([
                field("drawer"), field(&d.id), field(&d.udc_code),
                field(&d.filed_at.to_string()), field(&d.event_time.to_string()),
                field(if topology_drawer_dead(d) { "1" } else { "0" }),
                field(&d.tombstoned_at.map(|value| value.to_string()).unwrap_or_else(|| "-".into())),
                field(topology_drawer_sensitivity(d)),
                field(&d.parent_node_id),
                field(drawer_trust_spelling(d.trust())),
                field(drawer_state_spelling(d.state())),
                field(drawer_confidence_spelling(d.confidence())),
            ].concat());
        }
        let flag = |set: bool| if set { "1" } else { "0" };
        for tunnel in tunnels {
            records.push([
                field("tunnel"),
                field(tunnel.source_drawer_id.as_deref().unwrap_or("-")),
                field(tunnel.target_drawer_id.as_deref().unwrap_or("-")),
                field(&tunnel.filed_at.to_string()),
                field(&tunnel.tombstoned_at.map(|value| value.to_string()).unwrap_or_else(|| "-".into())),
                field(tunnel_kind_spelling(tunnel.kind)),
                field(tunnel_lifecycle_spelling(tunnel.lifecycle())),
                field(tunnel_strength_spelling(tunnel.strength())),
                field(flag(tunnel.is_contested())),
                field(flag(tunnel.is_retired())),
                field(flag(tunnel.is_endorsed())),
                field(sensitivity_spelling(tunnel_sensitivity_read_up(tunnel))),
            ].concat());
        }
        for fact in facts {
            records.push([
                field("fact"), field(&fact.id), field(&fact.subject), field(&fact.source_drawer_id),
                field(&fact.filed_at.to_string()),
            ].concat());
        }
        for node in &tree.nodes {
            let kind = match node.kind {
                EstateTreeNodeKind::Wing => "wing",
                EstateTreeNodeKind::Room => "room",
                EstateTreeNodeKind::Chest => "chest",
            };
            records.push([
                field("node"), field(&node.id), field(&node.parent_id), field(kind),
                field(&node.live_drawer_count.to_string()), field(flag(node.is_hidden)),
                field(node.display_name.as_deref().unwrap_or("-")),
            ].concat());
        }
        records.sort();
        let mut digest: u64 = 0xcbf2_9ce4_8422_2325;
        for record in records {
            for byte in record.bytes() {
                digest ^= byte as u64;
                digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
            }
            digest ^= 0xff;
            digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
        }
        TopologyInputsToken {
            drawer_count: drawers.len(),
            tunnel_count: tunnels.len(),
            fact_count: facts.len(),
            dead_drawer_count,
            dead_tunnel_count,
            max_filed_at,
            max_event_time,
            inputs_digest: digest,
        }
    }

    /// Stable, persistable fingerprint of these inputs. Two tokens are equal iff
    /// their fingerprints are equal, so the duty's dirty-check compares
    /// fingerprints — and the same comparison holds across process restarts when
    /// one side is loaded from disk.
    ///
    /// `max_filed_at` / `max_event_time` are epoch instants; a missing value is "-".
    /// The `cfN` prefix is the coordinate-frame recalculation floor; the segment
    /// after it is `TOPOLOGY_LIVE_RULE`.
    pub fn fingerprint(&self) -> String {
        let filed = self.max_filed_at.map(|v| v.to_string()).unwrap_or_else(|| "-".to_string());
        let event = self.max_event_time.map(|v| v.to_string()).unwrap_or_else(|| "-".to_string());
        format!(
            "cf{}:{}:{}:{}:{}:{}:{}:{}:{}:{}",
            crate::topology_projection::COORDINATE_FRAME_VERSION, TOPOLOGY_LIVE_RULE,
            self.drawer_count, self.tunnel_count, self.fact_count,
            self.dead_drawer_count, self.dead_tunnel_count, filed, event, self.inputs_digest
        )
    }
}
