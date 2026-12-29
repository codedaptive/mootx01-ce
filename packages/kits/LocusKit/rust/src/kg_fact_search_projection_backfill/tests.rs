use super::*;
use crate::drawer_store_inmemory::InMemoryDrawerStore;
use uuid::Uuid;

#[test]
fn uuid_typed_fact_projects_and_updates_by_uppercase_identity() {
    let store = InMemoryDrawerStore::new(1_700_000_000_000, None).unwrap();
    let storage = store.storage();
    let id = Uuid::parse_str("0F8E2A44-1111-4222-8333-444444444444").unwrap();
    let subject = Uuid::parse_str("3F8E2A44-1111-4222-8333-444444444444").unwrap();
    storage.row_store().insert("kg_facts", BTreeMap::from([
        ("id".into(), TypedValue::Uuid(id)),
        ("subject".into(), TypedValue::Uuid(subject)),
        ("predicate".into(), TypedValue::Text("p".into())),
        ("object".into(), TypedValue::Text("o".into())),
        ("sourceDrawerID".into(), TypedValue::Text("".into())),
        ("searchProjection".into(), TypedValue::Text("".into())),
        ("searchProjectionVersion".into(), TypedValue::Text("".into())),
    ])).unwrap();
    let report = run(storage.as_ref(), &|s, p, o| format!("{s}|{p}|{o}"), "v-test").unwrap();
    assert_eq!(report.updated, 1);
    let rows = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
    let row = rows.iter().find(|row| row.get("id") == Some(&TypedValue::Uuid(id))).unwrap();
    assert_eq!(row.get("searchProjection"), Some(&TypedValue::Text("3F8E2A44-1111-4222-8333-444444444444|p|o".into())));
    assert_eq!(row.get("searchProjectionVersion"), Some(&TypedValue::Text("v-test".into())));
}
