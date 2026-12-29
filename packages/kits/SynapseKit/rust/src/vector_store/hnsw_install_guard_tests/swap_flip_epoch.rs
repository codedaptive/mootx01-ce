// codechi:test zit
//! Install-guard tests: gates 11 and 12, swap retries under the flip epoch.

use super::*;

/// Gate 11 (SPEC B-13h): each attempt takes a fresh flip epoch
/// before its table read. The hook on the swap's first attempt opens and
/// commits a publish flip of another model, which moves the flip epoch and
/// leaves the swapped model's membership stamp as it was, so the first
/// attempt abandons through the flip epoch alone. The second attempt reads
/// the epoch again and installs. An attempt that reused an epoch read once
/// for the whole loop would see the flip on every attempt and abandon all
/// three.
#[test]
fn swap_retry_takes_fresh_flip_epoch_per_attempt() {
    let (_scratch, store, swapped) = stage_swap();
    let other_shadow = stage_other_shadow(&store);
    let builds_before = store.hnsw_build_count_for(MODEL);

    let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let stamps: Arc<Mutex<Option<(HnswMembershipStamp, HnswMembershipStamp)>>> = Arc::new(Mutex::new(None));
    let (hook_attempts, hook_stamps) = (attempts.clone(), stamps.clone());
    store.arm_hnsw_install_interleave(HnswInstallSite::Rebuild, move |s| {
        hook_attempts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let before = s.hnsw_membership_stamp_now(MODEL).expect("stamp before the other publish");
        // The seam was taken before this hook ran, so the other model's own
        // rebuild attempt inside this publish runs no hook and is not counted.
        s.publish_shadow_generation(&[OTHER_MODEL]).expect("publish the other model");
        let after = s.hnsw_membership_stamp_now(MODEL).expect("stamp after the other publish");
        *hook_stamps.lock().expect("stamps lock") = Some((before, after));
        // Count the swap's later attempts without interfering with them.
        arm_rebuild_probe(s, hook_attempts, 0);
    });
    store.publish_shadow_generation(&[MODEL]).expect("publish");
    let attempts = attempts.load(std::sync::atomic::Ordering::SeqCst);

    let (before, after) = stamps.lock().expect("stamps lock").expect("the first attempt ran the hook");
    assert_eq!(before, after,
        "gate 11: the other model's publish must leave the swapped model's membership stamp alone, \
         so the first attempt abandons through the flip epoch");
    assert_eq!(store.serving_generation(OTHER_MODEL).expect("other serving generation"), other_shadow,
        "gate 11: the other model's flip must commit inside the first attempt");
    assert_eq!(attempts, 2,
        "the other model's flip abandons the first attempt and the second installs; got {attempts} attempts");
    assert!(store.hnsw_index_resident(MODEL), "gate 11: the second attempt's graph must be resident");
    assert_eq!(store.hnsw_build_count_for(MODEL), builds_before + 1, "gate 11: exactly one attempt installs");
    assert_eq!(store.hnsw_resident_node_counts(MODEL), Some((COUNT, COUNT)),
        "the installed graph must hold the swapped rows");
    assert!(store.hnsw_graph_row_count(MODEL).expect("graph rows") > 0, "gate 11: the installed graph is persisted");
    assert_eq!(top_hit(&store, &swapped["swapped-0"]).as_deref(), Some("swapped-0"),
        "a swapped row must be the top hit of its own vector");
    assert_served_from_graph(&store, "gate 11");
}

// ── Gate 12: the third and last attempt installs ─────────

/// Gate 12 (SPEC B-13h): a write overtakes each
/// of the swap's first two rebuild attempts, so both abandon. The third
/// attempt is the last the swap makes; it takes a fresh stamp, reads both
/// writes, and installs and persists a graph that holds them, and the next
/// query is served from that graph. A swap that made fewer than three
/// attempts, or whose last attempt could not install, ends on the exact
/// index instead.
#[test]
fn swap_installs_graph_on_third_attempt_after_two_abandons() {
    let swap = swap_with_probe(2);
    let store = &swap.store;
    assert_eq!(swap.attempts, 3,
        "the writes abandon the first two attempts and the third installs; got {} attempts", swap.attempts);
    assert!(store.hnsw_index_resident(MODEL), "gate 12: the third attempt's graph must be resident");
    assert_eq!(store.hnsw_build_count_for(MODEL), swap.builds_before + 1, "gate 12: exactly one attempt installs");
    assert_eq!(store.hnsw_resident_node_counts(MODEL), Some((COUNT + 2, COUNT + 2)),
        "the installed graph must hold the swapped rows and both interleaved writes");
    assert!(store.hnsw_graph_row_count(MODEL).expect("graph rows") > 0, "gate 12: the installed graph is persisted");

    for n in 1..=2 {
        assert_eq!(top_hit(store, &attempt_vector(n)), Some(format!("written-during-attempt-{n}")),
            "the write committed during attempt {n} must be the top hit of its own vector");
    }
    assert_served_from_graph(store, "gate 12");
    assert_eq!(top_hit(store, &swap.swapped["swapped-0"]).as_deref(), Some("swapped-0"),
        "a swapped row must be the top hit of its own vector");
}
