// autonomic_governor/topology_snapshot_node_json.rs
//
// The `topology_snapshot_node_json` function.

use locus_kit::drawer::Drawer;

use super::drawer_confidence_spelling::drawer_confidence_spelling;
use super::drawer_state_spelling::drawer_state_spelling;
use super::drawer_trust_spelling::drawer_trust_spelling;

/// One snapshot node object. `udcCode` and `sensitivity` are inserted only when
/// set, so the keys are ABSENT (not null) for an unanchored node or one with no
/// sensitivity; `projected` adds the projection keys and coordinates.
///
/// `drawer` is the node's drawer row: it gives `trust`, `state` and
/// `confidence`. `placement` is the drawer's (room id, chest group id) from
/// `TopologyContainment`: `roomId` is absent without one, `chestGroupId` is
/// absent unless the drawer is chest-held. `factCount` is always present.
pub(super) fn topology_snapshot_node_json(
    node: &crate::topology_analysis::GraphTopologyNode,
    projected: Option<&crate::topology_projection::ProjectedNode>,
    drawer: Option<&Drawer>,
    placement: Option<&(String, Option<String>)>,
    fact_count: usize,
) -> serde_json::Value {
    let mut obj = serde_json::json!({
        "id": node.id,
        "nounType": 0,
        "communityId": node.community_id,
        "centrality": node.centrality,
        "anomaly": false,
        "lastActiveTs": node.last_active_ts,
        "createdTs": node.created_ts,
        "tombstonedTs": node.tombstoned_ts,
        "factCount": fact_count
    });
    if let Some(code) = &node.udc_code {
        obj["udcCode"] = serde_json::Value::String(code.clone());
    }
    if let Some(sensitivity) = &node.sensitivity {
        obj["sensitivity"] = serde_json::Value::String(sensitivity.clone());
    }
    if let Some(drawer) = drawer {
        obj["trust"] = serde_json::json!(drawer_trust_spelling(drawer.trust()));
        obj["state"] = serde_json::json!(drawer_state_spelling(drawer.state()));
        obj["confidence"] = serde_json::json!(drawer_confidence_spelling(drawer.confidence()));
    }
    if let Some((room_id, chest_group_id)) = placement {
        obj["roomId"] = serde_json::json!(room_id);
        if let Some(group) = chest_group_id {
            obj["chestGroupId"] = serde_json::json!(group);
        }
    }
    let Some(projected) = projected else {
        return obj;
    };
    if let Some(key) = &projected.community_key {
        obj["communityKey"] = serde_json::Value::String(key.clone());
    }
    if let Some(key) = &projected.fold_key {
        obj["foldKey"] = serde_json::Value::String(key.clone());
    }
    obj["x"] = serde_json::json!(projected.x);
    obj["y"] = serde_json::json!(projected.y);
    obj["z"] = serde_json::json!(projected.z);
    obj["representative"] = serde_json::json!(projected.representative);
    obj
}
