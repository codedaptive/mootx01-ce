// codechi:test zit
use super::support::{open_store, sample, NOW};
use crate::drawer_store::DrawerStore;

#[test]
fn associations_from_filters_source_and_orders() {
    let store = open_store();
    store
        .add_association(&sample("a-late", "r", "room-b", NOW + 300))
        .unwrap();
    store
        .add_association(&sample("a-early", "r", "room-b", NOW + 100))
        .unwrap();
    store
        .add_association(&sample("a-mid", "r", "room-b", NOW + 200))
        .unwrap();
    store
        .add_association(&sample("a-other", "other", "room-b", NOW + 150))
        .unwrap();

    let here = store.associations_from("wing-a", "r").unwrap();
    let other = store.associations_from("wing-a", "other").unwrap();
    let here_ids: Vec<&str> = here.iter().map(|a| a.id.as_str()).collect();
    let other_ids: Vec<&str> = other.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(here_ids, vec!["a-early", "a-mid", "a-late"]);
    assert_eq!(other_ids, vec!["a-other"]);
}

#[test]
fn tombstoned_excluded_from_edge_lookups_but_fetchable_by_id() {
    let store = open_store();
    let live = sample("a-live", "r", "room-b", NOW + 100);
    let mut dead = sample("a-dead", "r", "room-b", NOW + 200);
    dead.tombstoned_at = Some(NOW + 250);
    dead.removed_by_batch = Some("batch-1".to_string());
    store.add_association(&live).unwrap();
    store.add_association(&dead).unwrap();

    let from = store.associations_from("wing-a", "r").unwrap();
    let from_ids: Vec<&str> = from.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(from_ids, vec!["a-live"]);
    // Fetchable by id regardless of tombstone.
    assert_eq!(store.get_association("a-dead").unwrap(), Some(dead));
}

