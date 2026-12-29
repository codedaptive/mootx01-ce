// topology_projection/project.rs
//
// The `project` function.
// Over 150 lines: one function.

use crate::topology_analysis::{GraphTopology, GraphTopologyEdge, GraphTopologyNode};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::{
    COORDINATE_FRAME_VERSION, ProjectedNode, ProjectedCommunity, ProjectedFold, ProjectedBridge,
    Projection, Point,
};
use super::previous_snapshot::PreviousSnapshot;
use super::previous_node::PreviousNode;
use super::raw_group::RawGroup;
use super::bridge_key::BridgeKey;
use super::bridge_value::BridgeValue;
use super::partition_folds::partition_folds;
use super::stable_keys::stable_keys;
use super::accumulate_bridge::accumulate_bridge;
use super::aggregate_positions::aggregate_positions;
use super::previous_positions::previous_positions;
use super::previous_point::previous_point;
use super::top_members::top_members;
use super::dominant_code::dominant_code;
use super::hash_direction::hash_direction;

pub(crate) fn project(topology: &GraphTopology, previous_json: Option<&str>) -> Projection {
    let previous = previous_json
        .and_then(|body| serde_json::from_str::<PreviousSnapshot>(body).ok())
        .unwrap_or_default();
    let previous_nodes: HashMap<&str, &PreviousNode> = previous
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let reuse_coordinates = previous.coordinate_frame_version == Some(COORDINATE_FRAME_VERSION);

    let live: Vec<&GraphTopologyNode> = topology
        .nodes
        .iter()
        .filter(|node| node.community_id >= 0 && node.tombstoned_ts.is_none())
        .collect();
    let live_by_id: HashMap<&str, &GraphTopologyNode> =
        live.iter().map(|node| (node.id.as_str(), *node)).collect();
    let live_ids: HashSet<&str> = live_by_id.keys().copied().collect();
    let mut structural_edges: Vec<&GraphTopologyEdge> = topology
        .edges
        .iter()
        .filter(|edge| {
            edge.edge_type != "lattice"
                && edge.tombstoned_ts.is_none()
                && live_ids.contains(edge.source.as_str())
                && live_ids.contains(edge.target.as_str())
        })
        .collect();
    structural_edges.sort_by(|a, b| {
        a.source
            .cmp(&b.source)
            .then_with(|| a.target.cmp(&b.target))
            .then_with(|| a.edge_type.cmp(b.edge_type))
    });

    let mut adjacency: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut weighted_adjacency: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
    for edge in &structural_edges {
        if edge.source == edge.target {
            continue;
        }
        adjacency
            .entry(edge.source.clone())
            .or_default()
            .insert(edge.target.clone());
        adjacency
            .entry(edge.target.clone())
            .or_default()
            .insert(edge.source.clone());
        *weighted_adjacency
            .entry(edge.source.clone())
            .or_default()
            .entry(edge.target.clone())
            .or_default() += edge.weight;
        *weighted_adjacency
            .entry(edge.target.clone())
            .or_default()
            .entry(edge.source.clone())
            .or_default() += edge.weight;
    }

    let mut members_by_raw: BTreeMap<i64, Vec<&GraphTopologyNode>> = BTreeMap::new();
    for node in &live {
        members_by_raw
            .entry(node.community_id)
            .or_default()
            .push(*node);
    }
    for members in members_by_raw.values_mut() {
        members.sort_by(|a, b| a.id.cmp(&b.id));
    }
    let community_groups: Vec<RawGroup> = members_by_raw
        .iter()
        .map(|(raw, members)| RawGroup {
            raw_key: raw.to_string(),
            members: members.iter().map(|node| node.id.clone()).collect(),
        })
        .collect();
    let previous_community_by_member: HashMap<String, String> = previous
        .nodes
        .iter()
        .filter_map(|node| {
            node.community_key
                .as_ref()
                .filter(|key| !key.is_empty())
                .map(|key| (node.id.clone(), key.clone()))
        })
        .collect();
    let community_keys = stable_keys(&community_groups, &previous_community_by_member, "c");

    let mut fold_groups = Vec::new();
    for (raw, members) in &members_by_raw {
        for (index, ids) in partition_folds(members, &adjacency).into_iter().enumerate() {
            fold_groups.push(RawGroup {
                raw_key: format!("{raw}:{index}"),
                members: ids,
            });
        }
    }
    let previous_fold_by_member: HashMap<String, String> = previous
        .nodes
        .iter()
        .filter_map(|node| {
            node.fold_key
                .as_ref()
                .filter(|key| !key.is_empty())
                .map(|key| (node.id.clone(), key.clone()))
        })
        .collect();
    let fold_keys = stable_keys(&fold_groups, &previous_fold_by_member, "f");

    let mut community_key_by_node = HashMap::new();
    let mut fold_key_by_node = HashMap::new();
    for group in &community_groups {
        let stable = community_keys[&group.raw_key].clone();
        for id in &group.members {
            community_key_by_node.insert(id.clone(), stable.clone());
        }
    }
    for group in &fold_groups {
        let stable = fold_keys[&group.raw_key].clone();
        for id in &group.members {
            fold_key_by_node.insert(id.clone(), stable.clone());
        }
    }

    let centrality: HashMap<&str, f64> = topology
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.centrality))
        .collect();
    let mut bridge_values: BTreeMap<BridgeKey, BridgeValue> = BTreeMap::new();
    for edge in &structural_edges {
        let Some(source_community) = community_key_by_node.get(&edge.source) else {
            continue;
        };
        let Some(target_community) = community_key_by_node.get(&edge.target) else {
            continue;
        };
        let Some(source_fold) = fold_key_by_node.get(&edge.source) else {
            continue;
        };
        let Some(target_fold) = fold_key_by_node.get(&edge.target) else {
            continue;
        };
        if source_community != target_community {
            accumulate_bridge(
                "community",
                source_community,
                target_community,
                edge,
                &centrality,
                &mut bridge_values,
            );
        }
        if source_fold != target_fold {
            accumulate_bridge(
                "fold",
                source_fold,
                target_fold,
                edge,
                &centrality,
                &mut bridge_values,
            );
        }
    }

    // Stable keys survive a frame upgrade, but coordinates do not. Reset only
    // the spatial frame on a version mismatch.
    let previous_community_positions = if reuse_coordinates {
        previous_positions(&previous.communities)
    } else {
        HashMap::new()
    };
    let previous_fold_positions = if reuse_coordinates {
        previous_positions(&previous.folds)
    } else {
        HashMap::new()
    };
    let community_bridge_values: BTreeMap<BridgeKey, BridgeValue> = bridge_values
        .iter()
        .filter(|(key, _)| key.level == "community")
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    let community_positions = aggregate_positions(
        community_groups
            .iter()
            .map(|group| community_keys[&group.raw_key].clone())
            .collect(),
        &previous_community_positions,
        &community_bridge_values,
        0.72,
        Point::zero(),
    );

    let mut representatives = BTreeSet::new();
    for value in bridge_values.values() {
        if let Some((id, _)) = &value.source_representative {
            representatives.insert(id.clone());
        }
        if let Some((id, _)) = &value.target_representative {
            representatives.insert(id.clone());
        }
    }

    let mut fold_positions = HashMap::new();
    for community_group in &community_groups {
        let community_key = community_keys[&community_group.raw_key].clone();
        let center = community_positions
            .get(&community_key)
            .copied()
            .unwrap_or_else(Point::zero);
        let prefix = format!("{}:", community_group.raw_key);
        let mut local_keys: Vec<String> = fold_groups
            .iter()
            .filter(|group| group.raw_key.starts_with(&prefix))
            .map(|group| fold_keys[&group.raw_key].clone())
            .collect();
        local_keys.sort();
        let key_set: HashSet<&str> = local_keys.iter().map(String::as_str).collect();
        let prior: HashMap<String, Point> = local_keys
            .iter()
            .filter_map(|key| {
                previous_fold_positions
                    .get(key)
                    .map(|point| (key.clone(), *point))
            })
            .collect();
        let local_bridges: BTreeMap<BridgeKey, BridgeValue> = bridge_values
            .iter()
            .filter(|(key, _)| {
                key.level == "fold"
                    && key_set.contains(key.source.as_str())
                    && key_set.contains(key.target.as_str())
            })
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        fold_positions.extend(aggregate_positions(
            local_keys,
            &prior,
            &local_bridges,
            0.17,
            center,
        ));
    }
    let mut folds = Vec::new();
    let mut sorted_fold_groups = fold_groups.clone();
    sorted_fold_groups.sort_by_key(|group| fold_keys[&group.raw_key].clone());
    for group in &sorted_fold_groups {
        let fold_key = fold_keys[&group.raw_key].clone();
        let raw_community = group.raw_key.split(':').next().unwrap_or_default();
        let community_key = community_keys[raw_community].clone();
        let point = fold_positions
            .get(&fold_key)
            .copied()
            .unwrap_or_else(Point::zero);
        let top = top_members(&group.members, &centrality, 3);
        representatives.extend(top.iter().cloned());
        let codes: Vec<String> = group
            .members
            .iter()
            .filter_map(|id| {
                live_by_id
                    .get(id.as_str())
                    .and_then(|node| node.udc_code.clone())
            })
            .collect();
        folds.push(ProjectedFold {
            stable_key: fold_key,
            community_key,
            size: group.members.len(),
            point,
            representative_ids: top,
            dominant_udc_code: dominant_code(&codes),
        });
    }

    let mut communities = Vec::new();
    let mut sorted_community_groups = community_groups.clone();
    sorted_community_groups.sort_by_key(|group| community_keys[&group.raw_key].clone());
    for group in &sorted_community_groups {
        let stable_key = community_keys[&group.raw_key].clone();
        let point = community_positions
            .get(&stable_key)
            .copied()
            .unwrap_or_else(Point::zero);
        let top = top_members(&group.members, &centrality, 3);
        representatives.extend(top.iter().cloned());
        let codes: Vec<String> = group
            .members
            .iter()
            .filter_map(|id| {
                live_by_id
                    .get(id.as_str())
                    .and_then(|node| node.udc_code.clone())
            })
            .filter(|code| !code.is_empty() && code != "000")
            .collect();
        let mut counts = HashMap::new();
        for code in codes {
            *counts.entry(code).or_insert(0usize) += 1;
        }
        let dominant_count = counts.values().copied().max().unwrap_or(0);
        let fold_count = fold_groups
            .iter()
            .filter(|fold| fold.raw_key.starts_with(&format!("{}:", group.raw_key)))
            .count();
        communities.push(ProjectedCommunity {
            raw_id: group.raw_key.parse().unwrap_or(0),
            stable_key,
            size: group.members.len(),
            point,
            fold_count,
            representative_ids: top,
            classification_purity: if group.members.is_empty() {
                0.0
            } else {
                dominant_count as f64 / group.members.len() as f64
            },
        });
    }

    let mut live_positions = HashMap::new();
    for group in &sorted_fold_groups {
        let fold_key = &fold_keys[&group.raw_key];
        let Some(center) = fold_positions.get(fold_key).copied() else {
            continue;
        };
        let mut members = group.members.clone();
        members.sort();
        let member_set: HashSet<&str> = members.iter().map(String::as_str).collect();
        let spread = (0.025 + (members.len().max(1) as f64).sqrt() * 0.003).min(0.12);
        let mut positions = HashMap::new();
        let mut fixed = HashSet::new();
        for id in &members {
            if let Some(prior) = reuse_coordinates
                .then(|| previous_nodes.get(id.as_str()).and_then(|node| previous_point(node)))
                .flatten()
            {
                positions.insert(id.clone(), prior);
                fixed.insert(id.clone());
            } else {
                positions.insert(
                    id.clone(),
                    center.add(hash_direction(id).scale(spread)).bounded(),
                );
            }
        }
        let anchors = positions.clone();
        let movable: Vec<&String> = members.iter().filter(|id| !fixed.contains(*id)).collect();
        for _ in 0..16 {
            let mut next = positions.clone();
            for &id in &movable {
                let Some(neighbors) = weighted_adjacency.get(id) else {
                    continue;
                };
                let usable: Vec<(Point, f64)> = neighbors
                    .iter()
                    .filter_map(|(neighbor, weight)| {
                        if !member_set.contains(neighbor.as_str()) {
                            return None;
                        }
                        positions
                            .get(neighbor)
                            .copied()
                            .map(|position| (position, weight.max(0.01)))
                    })
                    .collect();
                if !usable.is_empty() {
                    let total: f64 = usable.iter().map(|(_, weight)| weight).sum();
                    let average = usable
                        .into_iter()
                        .fold(Point::zero(), |sum, (position, weight)| {
                            sum.add(position.scale(weight / total))
                        });
                    next.insert(
                        id.clone(),
                        anchors[id].scale(0.58).add(average.scale(0.42)).bounded(),
                    );
                }
            }
            positions = next;
        }
        live_positions.extend(positions);
    }

    let mut nodes_by_id = HashMap::with_capacity(topology.nodes.len());
    for node in &topology.nodes {
        if let (Some(community_key), Some(fold_key), Some(point)) = (
            community_key_by_node.get(&node.id),
            fold_key_by_node.get(&node.id),
            live_positions.get(&node.id),
        ) {
            nodes_by_id.insert(
                node.id.clone(),
                ProjectedNode {
                    community_key: Some(community_key.clone()),
                    fold_key: Some(fold_key.clone()),
                    x: point.x,
                    y: point.y,
                    z: point.z,
                    representative: representatives.contains(&node.id),
                },
            );
        } else {
            let point = reuse_coordinates
                .then(|| previous_nodes.get(node.id.as_str()).and_then(|node| previous_point(node)))
                .flatten()
                .unwrap_or_else(|| hash_direction(&node.id).scale(0.9).bounded());
            nodes_by_id.insert(
                node.id.clone(),
                ProjectedNode {
                    community_key: None,
                    fold_key: None,
                    x: point.x,
                    y: point.y,
                    z: point.z,
                    representative: false,
                },
            );
        }
    }

    let bridges = bridge_values
        .into_iter()
        .map(|(key, value)| ProjectedBridge {
            level: key.level,
            source_key: key.source,
            target_key: key.target,
            edge_type: key.edge_type,
            weight: value.weight,
            edge_count: value.count,
        })
        .collect();
    Projection {
        nodes_by_id,
        communities,
        folds,
        bridges,
    }
}
