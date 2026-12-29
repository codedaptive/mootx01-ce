// codechi:test zit
use super::support::{open_store, sample, NOW};
use crate::drawer_store::DrawerStore;

#[test]
fn associations_to_filters_target() {
    let store = open_store();
    store
        .add_association(&sample("a1", "room-a", "tr", NOW + 100))
        .unwrap();
    store
        .add_association(&sample("a2", "room-a", "tr", NOW + 200))
        .unwrap();
    store
        .add_association(&sample("a3", "room-a", "elsewhere", NOW + 150))
        .unwrap();

    let to_tr = store.associations_to("wing-b", "tr").unwrap();
    let to_tr_ids: Vec<&str> = to_tr.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(to_tr_ids, vec!["a1", "a2"]);
    let elsewhere = store.associations_to("wing-b", "elsewhere").unwrap();
    assert_eq!(elsewhere.len(), 1);
    assert_eq!(elsewhere[0].id, "a3");
}

