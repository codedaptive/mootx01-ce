// codechi:test zit
use super::support::{open_store, sample, NOW};
use crate::drawer_store::DrawerStore;

#[test]
fn learned_references_from_source_filters_and_orders() {
    let store = open_store();
    store
        .add_learned_reference(&sample("r-late", "cat-a", NOW + 300))
        .unwrap();
    store
        .add_learned_reference(&sample("r-early", "cat-a", NOW + 100))
        .unwrap();
    store
        .add_learned_reference(&sample("r-mid", "cat-a", NOW + 200))
        .unwrap();
    store
        .add_learned_reference(&sample("r-other", "cat-b", NOW + 150))
        .unwrap();

    let cat_a = store.learned_references_from_source("cat-a").unwrap();
    let cat_b = store.learned_references_from_source("cat-b").unwrap();
    let a_ids: Vec<&str> = cat_a.iter().map(|r| r.id.as_str()).collect();
    let b_ids: Vec<&str> = cat_b.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(a_ids, vec!["r-early", "r-mid", "r-late"]);
    assert_eq!(b_ids, vec!["r-other"]);
}

#[test]
fn tombstoned_excluded_from_source_lookup_but_fetchable_by_id() {
    let store = open_store();
    let live = sample("r-live", "cat-a", NOW + 100);
    let mut dead = sample("r-dead", "cat-a", NOW + 200);
    dead.tombstoned_at = Some(NOW + 250);
    dead.removed_by_batch = Some("batch-1".to_string());
    store.add_learned_reference(&live).unwrap();
    store.add_learned_reference(&dead).unwrap();

    let from = store.learned_references_from_source("cat-a").unwrap();
    let from_ids: Vec<&str> = from.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(from_ids, vec!["r-live"]);
    // Fetchable by id regardless of tombstone.
    assert_eq!(store.get_learned_reference("r-dead").unwrap(), Some(dead));
}
