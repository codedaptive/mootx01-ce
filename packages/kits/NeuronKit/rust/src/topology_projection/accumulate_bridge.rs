// topology_projection/accumulate_bridge.rs
//
// The `accumulate_bridge` function.

use crate::topology_analysis::GraphTopologyEdge;
use std::collections::{BTreeMap, HashMap};

use super::bridge_key::BridgeKey;
use super::bridge_value::BridgeValue;
use super::select_representative::select_representative;

pub(super) fn accumulate_bridge(
    level: &str,
    source: &str,
    target: &str,
    edge: &GraphTopologyEdge,
    centrality: &HashMap<&str, f64>,
    values: &mut BTreeMap<BridgeKey, BridgeValue>,
) {
    let (source_key, target_key, source_id, target_id) = if source < target {
        (source, target, edge.source.as_str(), edge.target.as_str())
    } else {
        (target, source, edge.target.as_str(), edge.source.as_str())
    };
    let key = BridgeKey {
        level: level.into(),
        source: source_key.into(),
        target: target_key.into(),
        edge_type: edge.edge_type.to_string(),
    };
    let value = values.entry(key).or_default();
    value.weight += edge.weight;
    value.count += 1;
    select_representative(
        &mut value.source_representative,
        source_id,
        *centrality.get(source_id).unwrap_or(&0.0),
    );
    select_representative(
        &mut value.target_representative,
        target_id,
        *centrality.get(target_id).unwrap_or(&0.0),
    );
}
