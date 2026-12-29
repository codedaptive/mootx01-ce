// autonomic_governor/topology_snapshot_edge_json.rs
//
// The `topology_snapshot_edge_json` function.

use super::topology_snapshot_edge_type::topology_snapshot_edge_type;

/// One snapshot edge object. `createdTs` / `tombstonedTs` are written as null
/// when unset. Tunnel edges also carry `contested`, `retired` and `endorsed`,
/// and `kind`, `lifecycle`, `strength` and `sensitivity` when set; kgFact and
/// nmf_bond edges carry none of the seven, so the keys are ABSENT, not null.
pub(super) fn topology_snapshot_edge_json(
    edge: &crate::topology_analysis::GraphTopologyEdge,
) -> serde_json::Value {
    let mut obj = serde_json::json!({
        "source": edge.source,
        "target": edge.target,
        "edgeType": topology_snapshot_edge_type(edge.edge_type),
        "weight": edge.weight,
        "decayedWeight": edge.weight,
        "createdTs": edge.created_ts,
        "tombstonedTs": edge.tombstoned_ts
    });
    if edge.edge_type != "tunnel" {
        return obj;
    }
    for (key, value) in [
        ("kind", &edge.kind),
        ("lifecycle", &edge.lifecycle),
        ("strength", &edge.strength),
        ("sensitivity", &edge.sensitivity),
    ] {
        if let Some(value) = value {
            obj[key] = serde_json::Value::String(value.clone());
        }
    }
    obj["contested"] = serde_json::Value::Bool(edge.contested);
    obj["retired"] = serde_json::Value::Bool(edge.retired);
    obj["endorsed"] = serde_json::Value::Bool(edge.endorsed);
    obj
}
