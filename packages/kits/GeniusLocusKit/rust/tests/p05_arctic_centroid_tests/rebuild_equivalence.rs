// codechi:test rit
use std::collections::{BTreeSet, HashMap};

use super::support::{add_encoded_drawers, as_json, environment, lane_checkpoints, membership, MODEL_ID, NOW};

/// Incremental folds, a removal and a move leave the same room lanes a rebuild builds. Twin of
/// Swift `incrementalLanesMatchRebuild`.
#[test]
fn incremental_lanes_match_a_rebuild() {
    let (fixture, coordinator, handle, vectors, _, _) = environment();
    let mut base = Vec::new();
    for room in 0..3 {
        base.extend(add_encoded_drawers(&coordinator, &handle, &vectors, &format!("eq-{room}"), 4, &format!("e{room}"), &fixture.model_version));
    }
    coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &base, NOW).unwrap();
    // Remove one drawer's vectors, move another, and re-fold the mover by membership.
    let (removed, mover) = (base[1].clone(), base[0].clone());
    coordinator.remove_container_centroid_sources(&handle, std::slice::from_ref(&removed), NOW).unwrap();
    vectors.delete_all_vectors(&removed, MODEL_ID).unwrap();
    coordinator.reanchor_at(&handle, &mover, Some("eq-2"), Some("engineering"), None, NOW).unwrap();
    coordinator.fold_container_centroid_sources(&handle, std::slice::from_ref(&mover), NOW).unwrap();
    let estate = coordinator.estate_for(&handle).unwrap();
    let rooms: BTreeSet<String> = base.iter().filter_map(|id| estate.drawer_by_id(id).unwrap()).map(|d| d.parent_node_id.to_lowercase()).collect();
    // Per room: (count, member digest, Arctic digest) exactly, and the sum, which a subtraction can
    // leave a rounding step away from a fresh add.
    let room_lanes = || -> HashMap<String, (serde_json::Value, Vec<f64>)> {
        lane_checkpoints(&coordinator, &handle).into_values().filter_map(|bytes| {
            let row = as_json(&bytes);
            let node = row["nodeId"].as_str()?.to_string();
            if !rooms.contains(&node) { return None; }
            let exact = serde_json::json!({ "count": row["accumulator"]["count"], "members": row["accumulator"]["members"], "arctic": row["arctic"] });
            let sum = row["accumulator"]["sum"].as_array()?.iter().filter_map(|v| v.as_f64()).collect();
            Some((node, (exact, sum)))
        }).collect()
    };
    let incremental = room_lanes();
    assert_eq!(incremental.len(), 3);
    assert!(membership(&coordinator, &handle, &base).values().all(|s| !s.contains(&removed)), "the removed drawer is in no lane");
    coordinator.rebuild_all_container_centroid_lanes(&handle, NOW, 10_000).unwrap();
    let rebuilt = room_lanes();
    assert_eq!(rebuilt.keys().collect::<BTreeSet<_>>(), incremental.keys().collect::<BTreeSet<_>>());
    for (node, (exact, sum)) in &incremental {
        let (other_exact, other_sum) = &rebuilt[node];
        assert_eq!(other_exact, exact, "count, member digest and Arctic digest equal a from-scratch rebuild");
        assert!(other_sum.len() == sum.len() && other_sum.iter().zip(sum).all(|(a, b)| (a - b).abs() < 1e-4));
    }
}

/// A lane row of the earlier format is overwritten by the next fold and the estate is owed a
/// rebuild. Twin of Swift `earlierFormatLaneRowIsReplacedAndOwesRebuild`.
#[test]
fn earlier_format_lane_row_is_replaced_and_owes_rebuild() {
    let (fixture, coordinator, handle, vectors, _, _) = environment();
    let base = add_encoded_drawers(&coordinator, &handle, &vectors, "legacy-room", 3, "g", &fixture.model_version);
    coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &base, NOW).unwrap();
    coordinator.settle_container_centroids(&handle, NOW).unwrap();
    assert!(!coordinator.container_centroids_owed(&handle).unwrap());
    // Rewrite the room's lane row in the earlier format: members listed inside the row, no
    // incarnation or digests.
    let room = coordinator.estate_for(&handle).unwrap().drawer_by_id(&base[0]).unwrap().unwrap().parent_node_id.to_lowercase();
    let (key, bytes) = lane_checkpoints(&coordinator, &handle).into_iter().find(|(_, b)| as_json(b)["nodeId"] == room.as_str()).unwrap();
    let current = as_json(&bytes);
    let sources: serde_json::Map<String, serde_json::Value> = base.iter().map(|id| (id.clone(), serde_json::json!({"revision": "r", "count": 1}))).collect();
    let legacy = serde_json::json!({
        "nodeId": room, "modelId": current["modelId"], "modelVersion": current["modelVersion"], "generation": current["generation"],
        "arcticTokens": { base[0].clone(): "t" },
        "accumulator": { "spaceId": current["accumulator"]["spaceId"], "sum": current["accumulator"]["sum"],
            "count": current["accumulator"]["count"], "needsRebuild": false, "sources": sources },
    });
    let store = coordinator.centroid_checkpoint_store_for_tests(&handle).unwrap();
    assert!(store.compare_and_swap(&queuekit::JobId(key.clone()), &queuekit::StreamId("p05-container-centroids".into()), Some(&bytes),
        &serde_json::to_vec(&legacy).unwrap(), substrate_types::hlc::HLC { physical_time: 1, logical_count: 0, node_id: 0 }).unwrap());
    let fresh = add_encoded_drawers(&coordinator, &handle, &vectors, "legacy-room", 1, "h", &fixture.model_version);
    coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &fresh, NOW).unwrap();
    let replaced = as_json(&lane_checkpoints(&coordinator, &handle)[&key]);
    assert!(replaced["incarnation"] == 0 && replaced["accumulator"].get("sources").is_none(), "the fold writes the current format over the earlier row");
    assert!(coordinator.container_centroids_owed(&handle).unwrap(), "an earlier-format row leaves the estate owed a rebuild");
    coordinator.settle_container_centroids(&handle, NOW).unwrap();
    let all: Vec<String> = base.iter().chain(&fresh).cloned().collect();
    assert_eq!(membership(&coordinator, &handle, &all).get(&key), Some(&all.iter().cloned().collect::<BTreeSet<_>>()), "the rebuild restores every member");
}

#[test]
fn moved_drawer_fold_matches_a_rebuild() {
    let (fixture, coordinator, handle, vectors, _, _) = environment();
    let mut base = Vec::new();
    for room in 0..4 {
        base.extend(add_encoded_drawers(&coordinator, &handle, &vectors, &format!("move-{room}"), 3, &format!("m{room}"), &fixture.model_version));
    }
    coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &base, NOW).unwrap();
    let mover = base[0].clone();
    coordinator.reanchor_at(&handle, &mover, Some("move-3"), Some("engineering"), None, NOW).unwrap();
    let incremental = membership(&coordinator, &handle, &base);
    assert_eq!(incremental.values().filter(|s| s.contains(&mover)).count(), 2, "the mover sits in its new room and the wing only");
    coordinator.rebuild_all_container_centroid_lanes(&handle, NOW, 10_000).unwrap();
    assert_eq!(membership(&coordinator, &handle, &base), incremental, "the incremental fold of a move equals a from-scratch rebuild");
}
