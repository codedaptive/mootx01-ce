// codechi:test rit

use locus_kit_schema_migrations::{upgrade_path, SchemaUpgradePath};
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;

use super::support::*;

#[test]
fn schema_20_estate_lands_at_current_repairing_the_event_time() {
    let db = TempDb::new();
    {
        let stamp = open(&db.path);
        stamp
            .open(&SchemaDeclaration::new("LocusKit", 20, schema_19().tables))
            .expect("stamp schema 20");
        assert_eq!(stamp.current_schema_version_for("LocusKit").unwrap(), 20);
        for (id, event_time) in [("d-dated", Some("2020-05-05T05:05:05Z")), ("d-undated", None)] {
            let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
            row.insert("id".into(), TypedValue::Text(id.into()));
            row.insert("content".into(), TypedValue::Text("v20 drawer".into()));
            row.insert("parent_node_id".into(), TypedValue::Text("n1".into()));
            row.insert("addedBy".into(), TypedValue::Text("test".into()));
            row.insert("filedAt".into(), TypedValue::Text("2024-01-01T00:00:00Z".into()));
            row.insert("embeddingModelID".into(), TypedValue::Text("t1".into()));
            row.insert("provenance".into(), TypedValue::Int(0));
            row.insert("adjectiveBitmap".into(), TypedValue::Int(0));
            row.insert("operationalBitmap".into(), TypedValue::Int(0));
            row.insert("lineageID".into(), TypedValue::Text(String::new()));
            row.insert("udcCode".into(), TypedValue::Text(String::new()));
            if let Some(event_time) = event_time {
                row.insert("eventTime".into(), TypedValue::Text(event_time.into()));
            }
            stamp.row_store().insert("drawers", row).expect("insert v20 drawer");
        }
        stamp.close().unwrap();
    }
    assert_eq!(upgrade_path(20), SchemaUpgradePath::Upgrade { from: 20 });
    let storage = open(&db.path);
    crate::support::upgrade(storage.as_ref());
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    let rows = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 2);
    let dated = rows.iter().find(|r| r.get("id") == Some(&TypedValue::Text("d-dated".into()))).expect("dated");
    let undated = rows.iter().find(|r| r.get("id") == Some(&TypedValue::Text("d-undated".into()))).expect("undated");
    assert_ne!(dated.get("eventTime"), dated.get("filedAt"), "the dated row keeps its own event time: {dated:?}");
    assert_eq!(undated.get("eventTime"), undated.get("filedAt"), "{undated:?}");
    storage.close().unwrap();
    storage.close().unwrap();
}
