use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use convergence_kit::{ConflictPolicy, SyncEngine, SyncValueMap};
use persistence_kit::{ColumnDeclaration, ColumnType, SchemaDeclaration, TableDeclaration, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use super::support::*;

fn held_text_key(policy: ConflictPolicy) {
    let a = estate(); let b = estate();
    b.storage.row_store().insert("items", values("alpha", "mine", "body")).unwrap();
    let (mut sender, mut receiver) = pair(&a, &b, policy);
    let receipt = deliver(&mut sender, &mut receiver, record("alpha", "theirs", "body", 200, None));
    assert_eq!((receipt.conflicts, receipt.pulled), (0, 1));
    assert_eq!(rows(&b, "items")[0]["title"], TypedValue::Text("mine".into()));
}
#[test]
fn non_uuid_text_key_append_only_held_row_is_a_no_op() { held_text_key(ConflictPolicy::AppendOnly); }
#[test]
fn non_uuid_text_key_local_wins_held_row_is_a_no_op() { held_text_key(ConflictPolicy::LocalWins); }

fn seed_column_hlcs(b: &Estate, id: &str) {
    for (name, time) in [("title", 200), ("body", 100)] {
        b.storage.row_store().insert("_fed_sync_meta_cols", BTreeMap::from([
            ("table_name".into(), TypedValue::Text("items".into())),
            ("primary_key".into(), TypedValue::Text(id.into())),
            ("column_name".into(), TypedValue::Text(name.into())),
            ("col_hlc_wire".into(), TypedValue::Blob(HLC::new(time, 0, 1).wire_bytes().to_vec())),
        ])).unwrap();
    }
}
#[test]
fn concurrent_peer_edit_survives_full_body_update() {
    let a = estate(); let b = memory_estate(); let id = Uuid::new_v4().to_string();
    b.storage.row_store().insert("items", values(&id, "peer", "old")).unwrap();
    let (mut sender, mut receiver) = pair(&a, &b, ConflictPolicy::FieldLevelLWW);
    seed_column_hlcs(&b, &id);
    let receipt = deliver(&mut sender, &mut receiver, record(&id, "stale", "new", 300, Some(&[("body", 300)])));
    assert_eq!((receipt.conflicts, receipt.pulled), (0, 1));
    let row = &rows(&b, "items")[0];
    assert_eq!(row["title"], TypedValue::Text("peer".into()));
    assert_eq!(row["body"], TypedValue::Text("new".into()));
    assert_eq!(meta(&b)["title"], HLC::new(200, 0, 1));
}
#[test]
fn absent_row_created_whole_with_only_changed_column_stamped() {
    let a = estate(); let b = memory_estate(); let id = Uuid::new_v4().to_string();
    let (mut sender, mut receiver) = pair(&a, &b, ConflictPolicy::FieldLevelLWW);
    deliver(&mut sender, &mut receiver, record(&id, "x", "y", 300, Some(&[("body", 300)])));
    assert_eq!(rows(&b, "items")[0], values(&id, "x", "y"));
    assert_eq!(meta(&b).keys().cloned().collect::<BTreeSet<_>>(), BTreeSet::from(["body".into()]));
}
#[test]
fn absent_row_with_leftover_column_hlcs_is_created_whole() {
    let a = estate(); let b = memory_estate(); let id = Uuid::new_v4().to_string();
    let (mut sender, mut receiver) = pair(&a, &b, ConflictPolicy::FieldLevelLWW);
    seed_column_hlcs(&b, &id);
    let receipt = deliver(&mut sender, &mut receiver, record(&id, "t", "b", 300, Some(&[("body", 300)])));
    assert_eq!((receipt.conflicts, receipt.pulled), (0, 1));
    let all = rows(&b, "items");
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].get("title"), Some(&TypedValue::Text("t".into())));
    assert_eq!(all[0].get("body"), Some(&TypedValue::Text("b".into())));
    assert_eq!(meta(&b), BTreeMap::from([("body".into(), HLC::new(300, 0, 1))]));
}

#[test]
fn held_row_read_failure_is_not_a_refusal() {
    let a = estate(); let raw = memory_estate(); let id = Uuid::new_v4().to_string();
    raw.storage.row_store().insert("items", values(&id, "peer", "old")).unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let b = Estate { storage: Arc::new(ReadFaultStorage { inner: raw.storage.clone(), hits: hits.clone() }), dir: None };
    let (mut sender, mut receiver) = pair(&a, &b, ConflictPolicy::FieldLevelLWW);
    let receipt = deliver(&mut sender, &mut receiver, record(&id, "stale", "new", 300, Some(&[("body", 300)])));
    assert_eq!((receipt.conflicts, receipt.pulled), (1, 0));
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    assert_eq!(rows(&raw, "items")[0], values(&id, "peer", "old"));

    let mut future = record(&id, "stale", "new", 400, Some(&[("body", 400)]));
    future.schema_version = 2;
    let receipt = deliver(&mut sender, &mut receiver, future);
    assert_eq!((receipt.conflicts, receipt.pulled), (0, 0));
    assert_eq!(rows(&raw, "_fed_pending_skew").len(), 1);
    receiver.disable().unwrap();
    let mut upgraded = manifest(ConflictPolicy::FieldLevelLWW, false);
    upgraded.schema_version = 2;
    receiver.enable(upgraded, b.storage.clone()).unwrap();
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    assert_eq!(rows(&raw, "_fed_pending_skew").len(), 1);
    assert_eq!(rows(&raw, "items")[0], values(&id, "peer", "old"));
}

#[test]
fn field_lww_partial_apply_keeps_not_null_columns() {
    let a = estate();
    let b = sqlite_estate(SchemaDeclaration::new("test-kit", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::new("id", ColumnType::Text),
            ColumnDeclaration::new("title", ColumnType::Text),
            ColumnDeclaration::new("body", ColumnType::Text)], vec!["id".into()])]));
    let id = Uuid::new_v4().to_string();
    let mut held = values(&id, "peer", "old");
    held.remove("sealed"); held.remove("score");
    b.storage.row_store().insert("items", held).unwrap();
    let (mut sender, mut receiver) = pair(&a, &b, ConflictPolicy::FieldLevelLWW);
    seed_column_hlcs(&b, &id);
    let mut incoming = record(&id, "stale", "new", 300, Some(&[("body", 300)]));
    let mut body = values(&id, "stale", "new");
    body.remove("sealed"); body.remove("score");
    incoming.values = Some(SyncValueMap::from_typed(body));
    let receipt = deliver(&mut sender, &mut receiver, incoming);
    assert_eq!((receipt.conflicts, receipt.pulled), (0, 1));
    let row = &rows(&b, "items")[0];
    assert_eq!(row["title"], TypedValue::Text("peer".into()));
    assert_eq!(row["body"], TypedValue::Text("new".into()));
}
