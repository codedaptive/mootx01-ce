// codechi:test rit
// Past 150 lines: its four tests and the cohort and centroid helpers only they use.

use std::collections::{BTreeMap, BTreeSet};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::signal_read::SignalReadResult;
use locus_kit::filter::Filter;

use super::support::{NOW, tombstone};
use super::span_estate::{encoded_estate, capture_span_indexed};

// MARK: - Container and Arctic reads

/// The room the container tests fold: five drawers, one span row each.
const COHORT_ROOM: &str = "span-cohort";

/// Five drawers in `COHORT_ROOM`, each with one span row on the x-axis. The room
/// folds to a cohort of five sources, above the three-source publication floor.
/// Returns the ids in sorted order: the container read hydrates representatives
/// from the first three ids in that order.
fn fold_cohort(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    let mut ids: Vec<String> = (0..5)
        .map(|i| {
            capture_span_indexed(
                coord,
                handle,
                &format!("rollout cohort member {i} records the same decision"),
                COHORT_ROOM,
                &[[100, 0]],
            )
        })
        .collect();
    ids.sort();
    ids
}

/// The container read for the rollout query. Asserts the read is served.
fn container_read(coord: &EstateCoordinator, handle: &EstateHandle) -> SignalReadResult {
    let read = coord
        .query_container_signal(handle, "rollout cohort decision", &Filter::All(vec![]), 8, None)
        .expect("container read");
    assert_eq!(read.read_receipt.availability, "available", "the container read is served");
    read
}

/// `query_container_signal` never names a tombstoned drawer as a representative.
/// The drawer is the smallest id in its cohort, so the read hydrates it as a
/// representative while live. After the tombstone, the cohort is folded again
/// from the live members and the drawer must not come back.
#[test]
fn container_representatives_drop_tombstoned_drawer() {
    let (coord, handle, storage) = encoded_estate();
    let ids = fold_cohort(&coord, &handle);
    let dead = ids[0].clone();
    let live: Vec<String> = ids[1..].to_vec();

    let build = coord.rebuild_container_centroids(&handle, NOW / 1000, 10_000).expect("rebuild");
    assert!(build.published >= 1, "the five-source room publishes: {build:?}");
    let before: Vec<String> = container_read(&coord, &handle)
        .items
        .iter()
        .filter_map(|item| item.container.as_ref())
        .flat_map(|c| c.representative_sources.iter().map(|s| s.id.clone()))
        .collect();
    assert!(before.contains(&dead), "the drawer is a representative while live: {before:?}");
    assert!(live.iter().any(|id| before.contains(id)), "live members are representatives: {before:?}");

    tombstone(&dead, &storage);
    let rebuilt = coord.rebuild_container_centroids(&handle, NOW / 1000, 10_000).expect("rebuild");
    assert!(rebuilt.published >= 1, "the four live members still publish: {rebuilt:?}");
    let after: Vec<String> = container_read(&coord, &handle)
        .items
        .iter()
        .filter_map(|item| item.container.as_ref())
        .flat_map(|c| c.representative_sources.iter().map(|s| s.id.clone()))
        .collect();
    assert!(!after.contains(&dead), "the tombstoned drawer is never a representative: {after:?}");
    assert!(live.iter().any(|id| after.contains(id)), "live members are still representatives: {after:?}");
}

/// Container lane rows keyed `"<node>|<space>"`, each as the fields a lane is
/// compared on: count, member digest and Arctic digest exactly, and the sum.
/// Mirrors p05's `lane_checkpoints`, which is private to that test module, and
/// reads the same lane stream.
fn centroid_lanes(coord: &EstateCoordinator, handle: &EstateHandle) -> BTreeMap<String, (serde_json::Value, Vec<f64>)> {
    let store = coord.centroid_checkpoint_store_for_tests(handle).expect("checkpoint store");
    let stream = queuekit::StreamId("p05-container-centroids".into());
    store
        .payloads(&stream)
        .expect("lane payloads")
        .into_iter()
        .filter_map(|bytes| {
            let row: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
            let key = format!("{}|{}", row["nodeId"].as_str()?, row["accumulator"]["spaceId"].as_str()?);
            let exact = serde_json::json!({
                "count": row["accumulator"]["count"],
                "members": row["accumulator"]["members"],
                "arctic": row["arctic"],
            });
            let sum = row["accumulator"]["sum"].as_array()?.iter().filter_map(|v| v.as_f64()).collect();
            Some((key, (exact, sum)))
        })
        .collect()
}

/// Ruling 5 pin. A drawer folded into the room's lanes while live, then
/// tombstoned in CorpusKit (a shared family keeps its vector rows), leaves the
/// lanes on removal exactly as a rebuild over the live drawers builds them. A
/// removal subtracts the member rows the fold stored and reads no tombstone
/// state: both ports skip the page loop, where the CorpusKit filter sits, when
/// removing.
#[test]
fn centroid_removal_subtracts_a_tombstoned_drawer() {
    let (coord, handle, storage) = encoded_estate();
    let ids = fold_cohort(&coord, &handle);
    let dead = ids[0].clone();
    coord.fold_container_centroid_sources(&handle, &ids, NOW).expect("fold");
    // On this estate the fold alone builds fewer lanes than a rebuild does, so the lane set is
    // completed by a rebuild before the removal. The removal is then measured against every lane
    // the drawer contributes to.
    coord.rebuild_all_container_centroid_lanes(&handle, NOW, 10_000).expect("rebuild");
    let full = centroid_lanes(&coord, &handle);
    assert!(full.values().any(|(exact, _)| exact["count"] == 5), "the five-drawer cohort is in a lane: {full:?}");

    tombstone(&dead, &storage);
    coord.remove_container_centroid_sources(&handle, std::slice::from_ref(&dead), NOW).expect("remove");
    let removed = centroid_lanes(&coord, &handle);

    // The reference: a rebuild over the live drawers, which excludes the tombstoned one.
    coord.rebuild_all_container_centroid_lanes(&handle, NOW, 10_000).expect("rebuild");
    let rebuilt = centroid_lanes(&coord, &handle);

    assert_eq!(
        removed.keys().collect::<BTreeSet<_>>(),
        rebuilt.keys().collect::<BTreeSet<_>>(),
        "the removal leaves the lanes a rebuild leaves"
    );
    for (key, (exact, sum)) in &removed {
        let (other_exact, other_sum) = &rebuilt[key];
        assert_eq!(exact, other_exact, "{key}: count, member digest and Arctic digest equal a rebuild over the live drawers");
        assert!(
            other_sum.len() == sum.len() && other_sum.iter().zip(sum).all(|(a, b)| (a - b).abs() < 1e-4),
            "{key}: the sum equals a rebuild's"
        );
    }
}

/// The Arctic cohort centroid counts only live members. The centroid vector is
/// not publicly readable, so this test reads the fold's public result instead:
/// each published container reports `distinct_source_count` and `span_count`
/// from the cohort the fold summed. Before the tombstone the room reports five
/// sources and five spans. After the tombstone and a rebuild it reports four of
/// each, so the tombstoned member is not in the centroid's cohort.
#[test]
fn cohort_counts_exclude_tombstoned_member() {
    let (coord, handle, storage) = encoded_estate();
    let ids = fold_cohort(&coord, &handle);
    let dead = ids[0].clone();

    coord.rebuild_container_centroids(&handle, NOW / 1000, 10_000).expect("rebuild");
    let before: Vec<(usize, usize)> = container_read(&coord, &handle)
        .items
        .iter()
        .filter_map(|item| item.container.as_ref())
        .map(|c| (c.distinct_source_count, c.span_count))
        .collect();
    assert!(before.contains(&(5, 5)), "the room folds five sources and five spans: {before:?}");

    tombstone(&dead, &storage);
    coord.rebuild_container_centroids(&handle, NOW / 1000, 10_000).expect("rebuild");
    let after: Vec<(usize, usize)> = container_read(&coord, &handle)
        .items
        .iter()
        .filter_map(|item| item.container.as_ref())
        .map(|c| (c.distinct_source_count, c.span_count))
        .collect();
    assert!(after.contains(&(4, 4)), "the room folds four live sources and four spans: {after:?}");
    assert!(
        !after.iter().any(|(sources, _)| *sources == 5),
        "no container still counts the tombstoned member: {after:?}"
    );
}

/// `query_arctic_signal` drops a tombstoned source from its ranked read. Every
/// drawer's span row matches the query, so each is read while live.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn query_arctic_signal_drops_tombstoned_source() {
    let (coord, handle, storage) = encoded_estate();
    let ids = fold_cohort(&coord, &handle);
    let dead = ids[0].clone();

    let arctic_ids = |coord: &EstateCoordinator| -> Vec<String> {
        let read = coord
            .query_arctic_signal(&handle, "rollout cohort decision", &Filter::All(vec![]), 16, None)
            .expect("arctic read");
        assert_eq!(read.read_receipt.availability, "available", "the Arctic read is served");
        read.items.into_iter().map(|item| item.id).collect()
    };

    let before = arctic_ids(&coord);
    assert!(before.contains(&dead), "the drawer is read while live: {before:?}");
    assert!(ids[1..].iter().all(|id| before.contains(id)), "every live member is read: {before:?}");

    tombstone(&dead, &storage);
    let after = arctic_ids(&coord);
    assert!(!after.contains(&dead), "the tombstoned drawer is not read: {after:?}");
    assert!(ids[1..].iter().all(|id| after.contains(id)), "every live member is still read: {after:?}");
}
