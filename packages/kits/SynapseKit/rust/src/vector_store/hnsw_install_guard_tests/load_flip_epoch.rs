// codechi:test zit
//! Install-guard test: gate 13, the query-path load under the flip epoch.

use super::*;

/// Gate 13 (SPEC B-13h): a query-path load whose table read a publish flip
/// overtook installs no graph, even when the flip did not touch the loaded
/// model's rows. The load takes the flip epoch before its table read; the
/// publish of another model inside the load's interleave opens and closes a
/// flip, which moves the epoch and leaves the loaded model's membership stamp
/// and the flip window as they were. The install is refused through the epoch
/// alone, no graph is resident, and the query is answered by the exact index
/// with the exact top hits. The next query, taking the epoch afresh, loads the
/// persisted topology: the refusal is for the overlap, not for the rows. A
/// load that compared only the flips open at its install, and not the epoch,
/// would install the graph here.
///
/// The other half of the guard, a flip still open at the install, needs a real
/// flip held open across a query: `load_refuses_install_while_publish_flip_open`
/// in `tests/shadow_swap_tests/flip_window.rs` drives one through its fault storage.
#[test]
fn load_refuses_install_after_publish_flip_moved_epoch() {
    let (_scratch, store, vectors) = seed();
    let other_shadow = stage_other_shadow(&store);
    // Drop the resident graph; the persisted topology stays in the table and
    // the next cosine query loads it.
    store.evict_float_indices();
    assert!(!store.hnsw_index_resident(MODEL), "setup: no graph may be resident before the load");
    assert!(store.hnsw_graph_row_count(MODEL).expect("graph rows") > 0, "setup: the topology must be persisted");
    let builds_before = store.hnsw_build_count_for(MODEL);

    // The membership stamps and flip epochs on both sides of the publish the
    // load's interleave runs.
    type Seen = (HnswMembershipStamp, HnswMembershipStamp, u64, u64);
    let seen: Arc<Mutex<Option<Seen>>> = Arc::new(Mutex::new(None));
    let hook_seen = seen.clone();
    store.arm_hnsw_install_interleave(HnswInstallSite::Load, move |s| {
        let stamp_before = s.hnsw_membership_stamp_now(MODEL).expect("stamp before the other publish");
        let epoch_before = s.registry_flip_epoch().expect("epoch before the other publish");
        s.publish_shadow_generation(&[OTHER_MODEL]).expect("publish the other model");
        let stamp_after = s.hnsw_membership_stamp_now(MODEL).expect("stamp after the other publish");
        let epoch_after = s.registry_flip_epoch().expect("epoch after the other publish");
        *hook_seen.lock().expect("seen lock") = Some((stamp_before, stamp_after, epoch_before, epoch_after));
    });
    // The first cosine query runs the load and its interleaved publish.
    let probe = &vectors["item-0"];
    let hits = store.find_nearest_float(probe, MODEL, 5, FloatMetric::Cosine).expect("first query");

    let (stamp_before, stamp_after, epoch_before, epoch_after) =
        seen.lock().expect("seen lock").expect("the load ran the interleave");
    assert_eq!(stamp_before, stamp_after,
        "gate 13: the other model's publish must leave the loaded model's membership stamp alone, \
         so the flip epoch is the only guard that can refuse the install");
    assert_ne!(epoch_before, epoch_after, "gate 13: the other model's publish must move the flip epoch");
    assert_eq!(flips_open(&store), 0, "gate 13: the flip must be closed again when the load reaches its install");
    assert_eq!(store.serving_generation(OTHER_MODEL).expect("other serving generation"), other_shadow,
        "gate 13: the other model's flip must commit inside the load");

    assert!(!store.hnsw_index_resident(MODEL),
        "gate 13: a load overtaken by a publish flip must not install its graph");
    assert_eq!(ids(&hits), exact_cosine_top(&vectors, probe, 5),
        "gate 13: the exact index must answer with the exact top hits");
    assert_eq!(hits[0].item_id, "item-0", "the probe's own row must be the top hit");
    assert!(hits.iter().all(|h| h.generation == 0), "only the serving generation may answer; got {:?}", ids(&hits));

    // With no flip overlapping, the next query loads the persisted topology.
    store.find_nearest_float(probe, MODEL, 5, FloatMetric::Cosine).expect("next query");
    assert_served_from_graph(&store, "gate 13");
    assert_eq!(store.hnsw_build_count_for(MODEL), builds_before, "gate 13: the graph must come from a load, never a rebuild");
}
