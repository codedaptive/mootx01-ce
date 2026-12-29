// codechi:test zit
//! delete_vector tombstones exactly one resident slot.

use super::*;

/// Deleting one vector of N leaves exactly that resident slot tombstoned
/// (the keyed delete resolves the slot without copying or scanning the
/// resident array) and every other vector stays searchable.
#[test]
fn delete_vector_tombstones_exactly_one_resident_slot() {
    let store = fresh_store();
    for i in 0..40u64 {
        store
            .add_vector(&format!("item-{i}"), &Engram::new(i + 1, 0, 0, 0), "minilm", "1.0.0", FILED_AT_1)
            .expect("add");
    }
    // Force the resident index to build before the delete.
    let _ = store.find_nearest(&Engram::new(1, 0, 0, 0), "minilm", 3).expect("search");
    let dead_slots = |snap: &synapsekit::engine::resident::ResidentVectorArray| -> Vec<usize> {
        (0..snap.count).filter(|&s| snap.is_tombstoned(s)).collect()
    };
    let before = store.resident_snapshot_for_testing();
    let dead_before = dead_slots(&before);
    store.delete_vector("item-13", "minilm").expect("delete");

    // Exactly one more slot is tombstoned, and it is item-13's.
    let snap = store.resident_snapshot_for_testing();
    let newly_dead: Vec<String> = dead_slots(&snap)
        .into_iter()
        .filter(|s| !dead_before.contains(s))
        .map(|s| snap.keys[s].item_id.clone())
        .collect();
    assert_eq!(newly_dead, vec!["item-13".to_string()]);
    assert_eq!(snap.live_count(), before.live_count() - 1);
    assert_eq!(store.get_vector("item-13", "minilm").expect("get"), None);
}
