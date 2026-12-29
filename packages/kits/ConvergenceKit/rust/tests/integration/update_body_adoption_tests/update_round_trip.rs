use std::collections::BTreeSet;
use std::sync::Arc;

use convergence_kit::{ConflictPolicy, FederationRelay, FederationSyncEngine, LocalIdentity, SyncEngine};
use persistence_kit::{TypedValue, deterministic_row_key};
use uuid::Uuid;

use super::support::*;

#[test]
fn update_stamps_only_changed_columns() {
    let e = estate(); let id = Uuid::new_v4().to_string();
    e.storage.row_store().insert("items", values(&id, "old", "body")).unwrap();
    let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()));
    engine.enable(manifest(ConflictPolicy::FieldLevelLWW, false), e.storage.clone()).unwrap();
    update(&e, &id, "title", "new");
    let rec = outbound(&e, "new");
    assert_eq!(rec.values.clone().unwrap().into_typed().unwrap(), values(&id, "new", "body"));
    assert_eq!(columns(&rec), BTreeSet::from(["title".into()]));
}

#[test]
fn update_body_forwards_like_insert() {
    let e = estate(); let id = Uuid::new_v4().to_string();
    let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()));
    engine.enable(manifest(ConflictPolicy::LastWriterWinsByHLC, true), e.storage.clone()).unwrap();
    e.storage.row_store().insert("items", values(&id, "old", "body")).unwrap();
    let insert = outbound(&e, "old").values.unwrap().into_typed().unwrap();
    update(&e, &id, "title", "new");
    let changed = outbound(&e, "new").values.unwrap().into_typed().unwrap();
    assert!(!insert.contains_key("score") && !changed.contains_key("score"));
    assert_eq!(insert.get("sealed"), Some(&TypedValue::Blob(vec![0, 255, 7])));
    assert_eq!(changed.get("sealed"), insert.get("sealed"));
    assert_eq!(insert.keys().collect::<Vec<_>>(), changed.keys().collect::<Vec<_>>());
}

#[test]
fn non_uuid_text_key_update_round_trip() {
    let a = estate(); let b = memory_estate();
    a.storage.row_store().insert("items", values("alpha", "v1", "body")).unwrap();
    b.storage.row_store().insert("items", values("alpha", "v1", "body")).unwrap();
    let (mut sender, mut receiver) = pair(&a, &b, ConflictPolicy::LastWriterWinsByHLC);
    update(&a, "alpha", "title", "v2");
    let rec = outbound(&a, "v2");
    assert_eq!(rec.row_key, deterministic_row_key("alpha"));
    assert_eq!(rec.values.unwrap().into_typed().unwrap()["id"], TypedValue::Text("alpha".into()));
    sender.push().unwrap();
    let receipt = receiver.pull().unwrap();
    assert_eq!((receipt.conflicts, receipt.pulled), (0, 1));
    let all = rows(&b, "items");
    assert_eq!(all.len(), 1);
    assert_eq!(all[0]["title"], TypedValue::Text("v2".into()));
}

#[test]
fn coalesced_updates_keep_both_changed_columns_stamped() {
    let e = estate(); let id = Uuid::new_v4().to_string();
    e.storage.row_store().insert("items", values(&id, "old", "old")).unwrap();
    let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()));
    engine.enable(manifest(ConflictPolicy::FieldLevelLWW, false), e.storage.clone()).unwrap();
    update(&e, &id, "body", "new");
    let earlier = outbound(&e, "old");
    let body_hlc = earlier.column_hlcs.unwrap().entries["body"];
    update(&e, &id, "title", "new");
    let rec = outbound(&e, "new");
    assert_eq!(rows(&e, "_fed_outbox").len(), 1);
    assert_eq!(columns(&rec), BTreeSet::from(["title".into(), "body".into()]));
    let stamps = &rec.column_hlcs.as_ref().unwrap().entries;
    assert_eq!(stamps.get("body"), Some(&body_hlc));
    assert!(stamps["body"] < stamps["title"]);
}
#[test]
fn uuid_text_key_update_round_trip() {
    let a = estate(); let b = estate(); let id = Uuid::new_v4().to_string().to_uppercase();
    a.storage.row_store().insert("items", values(&id, "old", "body")).unwrap();
    b.storage.row_store().insert("items", values(&id, "old", "body")).unwrap();
    let (mut sender, mut receiver) = pair(&a, &b, ConflictPolicy::LastWriterWinsByHLC);
    update(&a, &id, "title", "new");
    let rec = outbound(&a, "new");
    assert_eq!(rec.row_key, Uuid::parse_str(&id).unwrap());
    assert_eq!(rec.values.unwrap().into_typed().unwrap()["id"], TypedValue::Text(id.clone()));
    sender.push().unwrap(); receiver.pull().unwrap();
    let all = rows(&b, "items");
    assert_eq!(all.len(), 1);
    assert_eq!(all[0]["title"], TypedValue::Text("new".into()));
}
