//! Stable, persisted three-level projection for topology V3.
//!
//! Structural edges alone determine communities, folds, keys, bridges, and
//! coordinates. FDC codes are summarized only after that projection exists.
//
// Over 150 lines only because the inline test module stays in the root so test IDs hold (S-540); the code above the tests is 44 lines.

mod partition_folds;
mod coordinate_frame_version;
mod projected_node;
mod projected_community;
mod projected_fold;
mod projected_bridge;
mod projection;
mod point;
mod point_impl;
mod previous_snapshot;
mod previous_node;
mod previous_aggregate;
mod raw_group;
mod bridge_key;
mod bridge_value;
mod project;
mod distances;
mod stable_keys;
mod accumulate_bridge;
mod select_representative;
mod aggregate_positions;
mod previous_positions;
mod previous_point;
mod top_members;
mod dominant_code;
mod hash_direction;
mod fnv1a;

pub(crate) use coordinate_frame_version::COORDINATE_FRAME_VERSION;
pub(crate) use projected_node::ProjectedNode;
pub(crate) use projected_community::ProjectedCommunity;
pub(crate) use projected_fold::ProjectedFold;
pub(crate) use projected_bridge::ProjectedBridge;
pub(crate) use projection::Projection;
pub(crate) use point::Point;
pub(crate) use project::project;

#[cfg(test)]
use crate::topology_analysis::GraphTopology;
#[cfg(test)]
use std::collections::HashSet;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology_analysis::{GraphTopologyCommunity, GraphTopologyEdge, GraphTopologyNode};

    fn node(id: &str, community_id: i64, code: Option<&str>) -> GraphTopologyNode {
        GraphTopologyNode {
            id: id.into(),
            community_id,
            centrality: if id == "a" { 1.0 } else { 0.5 },
            last_active_ts: None,
            created_ts: Some("2026-01-01T00:00:00Z".into()),
            tombstoned_ts: None,
            udc_code: code.map(str::to_owned),
            sensitivity: None,
        }
    }

    fn edge(source: &str, target: &str, edge_type: &'static str) -> GraphTopologyEdge {
        GraphTopologyEdge {
            source: source.into(),
            target: target.into(),
            edge_type,
            weight: if edge_type == "tunnel" { 1.0 } else { 0.3 },
            created_ts: None,
            tombstoned_ts: None,
            kind: None,
            lifecycle: None,
            strength: None,
            contested: false,
            retired: false,
            endorsed: false,
            sensitivity: None,
        }
    }

    #[test]
    fn fdc_does_not_change_keys_positions_or_bridges() {
        let make = |codes: [Option<&str>; 3]| GraphTopology {
            nodes: vec![
                node("a", 0, codes[0]),
                node("b", 0, codes[1]),
                node("c", 1, codes[2]),
            ],
            edges: vec![
                edge("a", "b", "tunnel"),
                edge("b", "c", "kgFact"),
                edge("a", "c", "lattice"),
            ],
            community_count: 2,
            communities: vec![
                GraphTopologyCommunity {
                    id: 0,
                    size: 2,
                    dominant_udc_code: String::new(),
                },
                GraphTopologyCommunity {
                    id: 1,
                    size: 1,
                    dominant_udc_code: String::new(),
                },
            ],
        };
        let first = project(&make([Some("362.4"), Some("362.4"), Some("900")]), None);
        let second = project(&make([Some("001"), Some("700"), None]), None);
        assert_eq!(
            first
                .communities
                .iter()
                .map(|c| &c.stable_key)
                .collect::<Vec<_>>(),
            second
                .communities
                .iter()
                .map(|c| &c.stable_key)
                .collect::<Vec<_>>()
        );
        assert_eq!(first.nodes_by_id["a"].x, second.nodes_by_id["a"].x);
        assert!(first
            .bridges
            .iter()
            .all(|bridge| bridge.edge_type == "kgFact"));
    }

    #[test]
    fn local_coordinates_respond_to_structural_relationships() {
        let make = |edges| GraphTopology {
            nodes: vec![node("a", 0, None), node("b", 0, None), node("c", 0, None)],
            edges,
            community_count: 1,
            communities: vec![GraphTopologyCommunity {
                id: 0,
                size: 3,
                dominant_udc_code: String::new(),
            }],
        };
        let first = project(&make(vec![edge("a", "b", "tunnel")]), None);
        let second = project(&make(vec![edge("b", "c", "tunnel")]), None);
        assert_eq!(first.nodes_by_id["a"].x, -0.34372757293757106);
        assert_eq!(first.nodes_by_id["a"].y, -0.44612174568373836);
        assert_eq!(first.nodes_by_id["b"].x, -0.3630845216131912);
        assert_eq!(first.nodes_by_id["b"].y, -0.45488673264244267);
        assert_ne!(first.nodes_by_id["a"].x, second.nodes_by_id["a"].x);
        assert_ne!(first.nodes_by_id["b"].y, second.nodes_by_id["b"].y);
    }

    #[test]
    fn overlap_preserves_keys_and_coordinates_after_raw_label_change() {
        let original = GraphTopology {
            nodes: vec![node("a", 0, None), node("b", 0, None)],
            edges: vec![edge("a", "b", "tunnel")],
            community_count: 1,
            communities: vec![GraphTopologyCommunity {
                id: 0,
                size: 2,
                dominant_udc_code: String::new(),
            }],
        };
        let first = project(&original, None);
        let community = &first.communities[0];
        let fold = &first.folds[0];
        assert_eq!(community.stable_key, "c-e5d6bb19042a894f");
        assert_eq!(fold.stable_key, "f-e5d6bb19042a894f");
        let previous_nodes: Vec<_> = first
            .nodes_by_id
            .iter()
            .map(|(id, node)| {
                serde_json::json!({
                    "id": id, "communityKey": node.community_key, "foldKey": node.fold_key,
                    "x": node.x, "y": node.y, "z": node.z
                })
            })
            .collect();
        let previous = serde_json::json!({
            "coordinateFrameVersion": COORDINATE_FRAME_VERSION,
            "nodes": previous_nodes,
            "communities": [{"stableKey": community.stable_key, "x": community.point.x,
                               "y": community.point.y, "z": community.point.z}],
            "folds": [{"stableKey": fold.stable_key, "x": fold.point.x,
                        "y": fold.point.y, "z": fold.point.z}]
        })
        .to_string();
        let grown = GraphTopology {
            nodes: vec![node("a", 9, None), node("b", 9, None), node("new", 9, None)],
            edges: vec![edge("a", "b", "tunnel"), edge("b", "new", "tunnel")],
            community_count: 1,
            communities: vec![GraphTopologyCommunity {
                id: 9,
                size: 3,
                dominant_udc_code: String::new(),
            }],
        };
        let second = project(&grown, Some(&previous));
        assert_eq!(second.communities[0].stable_key, community.stable_key);
        assert_eq!(second.folds[0].stable_key, fold.stable_key);
        assert!((second.nodes_by_id["a"].x - first.nodes_by_id["a"].x).abs() < 1e-15);
    }

    #[test]
    fn coordinate_frame_upgrade_preserves_keys_but_resets_positions() {
        let topology = GraphTopology {
            nodes: vec![node("a", 0, None), node("b", 0, None)],
            edges: vec![edge("a", "b", "tunnel")],
            community_count: 1,
            communities: vec![GraphTopologyCommunity {
                id: 0, size: 2, dominant_udc_code: String::new(),
            }],
        };
        let first = project(&topology, None);
        let community = &first.communities[0];
        let fold = &first.folds[0];
        let snapshot = |version| serde_json::json!({
            "coordinateFrameVersion": version,
            "nodes": first.nodes_by_id.iter().map(|(id, value)| serde_json::json!({
                "id": id, "communityKey": value.community_key, "foldKey": value.fold_key,
                "x": 0.21, "y": 0.22, "z": 0.23
            })).collect::<Vec<_>>(),
            "communities": [{"stableKey": community.stable_key, "x": 0.31, "y": 0.32, "z": 0.33}],
            "folds": [{"stableKey": fold.stable_key, "x": 0.41, "y": 0.42, "z": 0.43}]
        }).to_string();

        let old = snapshot(1);
        let upgraded = project(&topology, Some(&old));
        assert_eq!(upgraded.communities[0].stable_key, community.stable_key);
        assert_eq!(upgraded.folds[0].stable_key, fold.stable_key);
        assert_ne!(upgraded.communities[0].point.x, 0.31);
        assert_ne!(upgraded.nodes_by_id["a"].x, 0.21);

        let current = snapshot(COORDINATE_FRAME_VERSION);
        let continued = project(&topology, Some(&current));
        assert_eq!(continued.communities[0].point.x, 0.31);
        assert_eq!(continued.nodes_by_id["a"].x, 0.21);
    }

    #[test]
    fn coordinate_axes_are_decorrelated() {
        let count = 512;
        let topology = GraphTopology {
            nodes: (0..count).map(|index| node(&format!("axis-{index}"), index, None)).collect(),
            edges: vec![],
            community_count: count as usize,
            communities: (0..count).map(|id| GraphTopologyCommunity {
                id, size: 1, dominant_udc_code: String::new(),
            }).collect(),
        };
        let projection = project(&topology, None);
        let correlation = |lhs: Vec<f64>, rhs: Vec<f64>| {
            let n = lhs.len() as f64;
            let l_mean = lhs.iter().sum::<f64>() / n;
            let r_mean = rhs.iter().sum::<f64>() / n;
            let covariance = lhs.iter().zip(&rhs)
                .map(|(l, r)| (l - l_mean) * (r - r_mean)).sum::<f64>();
            let l_variance = lhs.iter().map(|v| (v - l_mean).powi(2)).sum::<f64>();
            let r_variance = rhs.iter().map(|v| (v - r_mean).powi(2)).sum::<f64>();
            covariance / (l_variance * r_variance).sqrt()
        };
        let x = projection.communities.iter().map(|c| c.point.x).collect::<Vec<_>>();
        let y = projection.communities.iter().map(|c| c.point.y).collect::<Vec<_>>();
        let z = projection.communities.iter().map(|c| c.point.z).collect::<Vec<_>>();
        assert!(correlation(x.clone(), y.clone()).abs() < 0.12);
        assert!(correlation(x, z.clone()).abs() < 0.12);
        assert!(correlation(y, z).abs() < 0.12);
    }

    #[test]
    fn minor_overlap_does_not_reuse_replaced_identity() {
        let previous = serde_json::json!({
            "nodes": [
                {"id":"a","communityKey":"c-old","foldKey":"f-old","x":0.1,"y":0.2,"z":0.3},
                {"id":"b","communityKey":"c-old","foldKey":"f-old","x":0.2,"y":0.2,"z":0.3},
                {"id":"c","communityKey":"c-old","foldKey":"f-old","x":0.3,"y":0.2,"z":0.3}
            ],
            "communities": [{"stableKey":"c-old","x":0.2,"y":0.2,"z":0.3}],
            "folds": [{"stableKey":"f-old","x":0.2,"y":0.2,"z":0.3}]
        })
        .to_string();
        let topology = GraphTopology {
            nodes: vec![
                node("a", 9, None),
                node("new-1", 9, None),
                node("new-2", 9, None),
                node("new-3", 9, None),
            ],
            edges: vec![
                edge("a", "new-1", "tunnel"),
                edge("new-1", "new-2", "tunnel"),
                edge("new-2", "new-3", "tunnel"),
            ],
            community_count: 1,
            communities: vec![GraphTopologyCommunity {
                id: 9,
                size: 4,
                dominant_udc_code: String::new(),
            }],
        };
        let projected = project(&topology, Some(&previous));
        assert_ne!(projected.communities[0].stable_key, "c-old");
        assert_ne!(projected.folds[0].stable_key, "f-old");
    }

    #[test]
    fn large_community_splits_into_bounded_folds() {
        let nodes: Vec<_> = (0..400)
            .map(|i| node(&format!("n{i:03}"), 0, None))
            .collect();
        let edges: Vec<_> = (1..400)
            .map(|i| edge(&format!("n{:03}", i - 1), &format!("n{i:03}"), "tunnel"))
            .collect();
        let topology = GraphTopology {
            nodes,
            edges,
            community_count: 1,
            communities: vec![GraphTopologyCommunity {
                id: 0,
                size: 400,
                dominant_udc_code: String::new(),
            }],
        };
        let projected = project(&topology, None);
        assert_eq!(projected.folds.len(), 3);
        assert_eq!(
            projected.folds.iter().map(|fold| fold.size).sum::<usize>(),
            400
        );
        assert_eq!(
            projected
                .nodes_by_id
                .values()
                .filter_map(|node| node.fold_key.as_ref())
                .collect::<HashSet<_>>()
                .len(),
            3
        );
    }
}
