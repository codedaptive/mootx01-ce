// codechi:test zut
use super::skipping::Skipping;
use super::support::*;
use persistence_kit::{inmemory::InMemoryStorage, Storage, StoragePredicate, TypedValue, IN_LIST_CHUNK_SIZE};

#[test]
fn room_members_warns_skipped_count_once() {
    const IDS: [&str; 5] = [
        "00000000-0000-0000-0000-00000000000A",
        "00000000-0000-0000-0000-00000000000a",
        "00000000-0000-0000-0000-00000000000b",
        "00000000-0000-0000-0000-00000000000C",
        "00000000-0000-0000-0000-00000000000d",
    ];
    let storage = Arc::new(Skipping {
        base: InMemoryStorage::with_estate(Uuid::new_v4()),
        ids: &[IDS[1], IDS[2], IDS[4]],
    });
    let store = InMemoryDrawerStore::with_dyn_storage(storage.clone(), 1_700_000_000_000, None).unwrap();
    let estate = Estate::create(Arc::new(store), OwnerCredentials::new("owner"), None).unwrap();
    let seed = basic_capture(&estate, "member", "study");
    let mut warnings = Vec::new();
    let clean = estate.room_members_with(DEFAULT_WING_NAME, "study", &mut |w| warnings.push(w.to_owned())).unwrap();
    assert_eq!(clean.len(), 1);
    assert_eq!(clean[0].drawer_id, seed.id);
    assert!(warnings.is_empty());

    let nodes = estate.node_store().unwrap();
    let room = Uuid::parse_str(&seed.parent_node_id).unwrap();
    let mut parents = vec![room];
    for index in 0..IN_LIST_CHUNK_SIZE / 2 {
        parents.push(nodes.create_chest(room, &format!("{index:0128x}"), 1_700_000_002_000).unwrap().id);
    }
    parents.sort();
    let first = parents[0];
    let last = *parents.last().unwrap();
    let rows = storage.row_store();
    let template = rows.query("drawers", None, &[], None, None).unwrap().remove(0).values;
    rows.delete("drawers", &StoragePredicate::IsTrue).unwrap();
    for (id, parent) in IDS.into_iter().zip([last, first, first, last, last]) {
        let mut values = template.clone();
        values.insert("id".into(), TypedValue::Text(id.into()));
        values.insert("parent_node_id".into(), TypedValue::Text(parent.to_string()));
        rows.insert("drawers", values).unwrap();
    }
    let members = estate.room_members_with(DEFAULT_WING_NAME, "study", &mut |w| warnings.push(w.to_owned())).unwrap();
    assert_eq!(members.iter().map(|m| m.drawer_id.as_str()).collect::<Vec<_>>(), [IDS[0], IDS[3]]);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].split(|c: char| !c.is_ascii_digit()).any(|token| token == "3"));
}
