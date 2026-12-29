// codechi:test zit
use std::collections::BTreeSet;

use super::support::{add_encoded_drawers, as_json, environment, lane_checkpoints, member_rows, rewind, NOW};

// MARK: keyed fold (Swift twin: keyedFoldReadsOnlyTouchedContainersAndMatchesFullFold)

#[test]
// slow: twelve checkpointed rooms preserve the asserted 13-lane baseline while both fold paths are compared.
fn keyed_fold_reads_only_touched_containers_and_matches_the_full_fold() {
    let (fixture, coordinator, handle, vectors, _, _) = environment();
    let mut base = Vec::new();
    for room in 0..12 {
        base.extend(add_encoded_drawers(&coordinator, &handle, &vectors, &format!("bulk-{room}"), 3, &format!("b{room}"), &fixture.model_version));
    }
    coordinator.fold_container_centroid_sources(&handle, &base, NOW).unwrap();
    let (before_lanes, before_members) = (lane_checkpoints(&coordinator, &handle), member_rows(&coordinator, &handle));
    assert!(before_lanes.len() >= 13, "twelve rooms and the wing each hold a lane checkpoint");
    assert!(before_members.len() >= base.len() * 2, "each drawer is a member of its room and its wing");

    // A batch of three: one drawer in an existing room, two in a room that has no checkpoint yet.
    let mut batch = add_encoded_drawers(&coordinator, &handle, &vectors, "bulk-0", 1, "n0", &fixture.model_version);
    batch.extend(add_encoded_drawers(&coordinator, &handle, &vectors, "fresh-room", 2, "n1", &fixture.model_version));
    let rows_before_keyed = coordinator.centroid_checkpoint_rows_read();
    coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &batch, NOW).unwrap();
    let keyed_rows = coordinator.centroid_checkpoint_rows_read() - rows_before_keyed;
    assert!(keyed_rows <= 2, "only the existing room and the wing hold a checkpoint the batch can touch; read {keyed_rows}");
    let (after_keyed_lanes, after_keyed_members) = (lane_checkpoints(&coordinator, &handle), member_rows(&coordinator, &handle));

    // Rewind to the pre-batch checkpoints, then fold the same batch by membership.
    rewind(&coordinator, &handle, &before_lanes, &before_members);
    let rows_before_full = coordinator.centroid_checkpoint_rows_read();
    coordinator.fold_container_centroid_sources(&handle, &batch, NOW).unwrap();
    let full_rows = coordinator.centroid_checkpoint_rows_read() - rows_before_full;
    assert!(full_rows <= 2, "a fresh source has no member rows, so the membership fold reads the same containers; read {full_rows}");
    let (after_full_lanes, after_full_members) = (lane_checkpoints(&coordinator, &handle), member_rows(&coordinator, &handle));
    assert_eq!(after_full_lanes.keys().collect::<BTreeSet<_>>(), after_keyed_lanes.keys().collect::<BTreeSet<_>>());
    for (key, bytes) in &after_keyed_lanes {
        assert_eq!(as_json(bytes), as_json(&after_full_lanes[key]), "lane {key} differs between keyed and membership fold");
    }
    assert_eq!(after_full_members.keys().collect::<BTreeSet<_>>(), after_keyed_members.keys().collect::<BTreeSet<_>>());
    for (id, bytes) in &after_keyed_members {
        assert_eq!(as_json(bytes), as_json(&after_full_members[id]), "member {id} differs between keyed and membership fold");
    }
}

/// A fold's checkpoint reads and writes do not grow with the size of the containers it touches.
/// Twin of Swift `foldCostIsIndependentOfContainerSize`.
#[test]
fn fold_cost_is_independent_of_container_size() {
    let (fixture, coordinator, handle, vectors, _, _) = environment();
    // Five extra UUIDs exceed the 64-byte allowance if a checkpoint carries its
    // members, so three versus eight drawers still detects size-dependent I/O.
    let mut seed = add_encoded_drawers(&coordinator, &handle, &vectors, "cost-small", 3, "s", &fixture.model_version);
    seed.extend(add_encoded_drawers(&coordinator, &handle, &vectors, "cost-large", 8, "l", &fixture.model_version));
    coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &seed, NOW).unwrap();
    let cost = |room: &str, tag: &str, keyed: bool| {
        let batch = add_encoded_drawers(&coordinator, &handle, &vectors, room, 1, tag, &fixture.model_version);
        let rows = coordinator.centroid_checkpoint_rows_read();
        let (read, written) = coordinator.centroid_checkpoint_bytes();
        if keyed { coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &batch, NOW).unwrap(); }
        else { coordinator.fold_container_centroid_sources(&handle, &batch, NOW).unwrap(); }
        let (read_after, written_after) = coordinator.centroid_checkpoint_bytes();
        (coordinator.centroid_checkpoint_rows_read() - rows, read_after - read, written_after - written)
    };
    for keyed in [true, false] {
        let small = cost("cost-small", &format!("xs{keyed}"), keyed);
        let large = cost("cost-large", &format!("xl{keyed}"), keyed);
        // The same rows each way (the room and the wing); only the digits of a sum and a count can
        // differ in size.
        assert!(small.0 == large.0 && small.0 == 2, "rows {} vs {}", small.0, large.0);
        assert!(small.1.abs_diff(large.1) < 64, "bytes read {} vs {}", small.1, large.1);
        assert!(small.2.abs_diff(large.2) < 64, "bytes written {} vs {}", small.2, large.2);
    }
}
