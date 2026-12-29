// codechi:test rit
//! The inbound seam refuses tunnels, drawers and facts with undeclared
//! access, writing nothing.
//! `Seam` serves only these tests, so it stays here, not in support.rs.

use std::collections::BTreeMap;
use std::sync::Arc;
use crate::scratch::ScratchDir;
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::*;
use uuid::Uuid;

/// A seam over SQLite tables shaped only as far as the refusals read them:
/// the refusals run before any read of the stored row. The estate lives in a
/// scratch directory that drops with the seam. The storage fields are declared
/// before `_scratch`, and fields drop in declaration order, so both storage
/// handles close before the directory and its SQLite siblings go.
struct Seam { base: Arc<dyn Storage>, seam: InboundSyncStorage, _scratch: ScratchDir }
fn seam() -> Seam {
    let scratch = ScratchDir::new("tier-cleanup");
    let path = scratch.file("tier-cleanup.sqlite");
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 });
    let base: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("create"));
    let table = |name: &str| TableDeclaration::new(name,
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::bitmap("adjectiveBitmap"),
             ColumnDeclaration::bitmap("operationalBitmap")],
        vec!["id".to_string()]);
    base.open(&SchemaDeclaration::new("TierCleanupTest", 1,
        vec![table("drawers"), table("kg_facts"), table("tunnels")])).expect("schema");
    Seam { seam: InboundSyncStorage::new(base.clone(), crate::support::fixed_clock::fixed_clock()), base, _scratch: scratch }
}
fn rows(s: &Seam, table: &str) -> Vec<BTreeMap<String, TypedValue>> {
    s.base.row_store().query(table, None, &[], None, None).unwrap().into_iter().map(|r| r.values).collect()
}
fn sent(id: &str, key: &str, adjective: i64) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("id".to_string(), TypedValue::Text(id.into())), (key.to_string(), TypedValue::Bitmap(adjective))])
}

#[test]
fn an_inbound_tunnel_with_undeclared_access_or_secret_with_public_is_refused_naming_no_value_and_nothing_is_written() {
    let s = seam();
    s.base.row_store().insert("tunnels", sent("t1", "adjectiveBitmap", 0)).unwrap();
    for (adjective, field) in [(8i64 << 6, "sensitivity"), (17 << 6, "sensitivity"), (50 << 6, "sensitivity"), (9 << 18, "trust"),
                               (48 << 6 | 32 << 12, "I-22")] {
        for id in ["t1", "t2"] {
            for path in ["insert_sync", "upsert_sync", "transaction"] {
                if path == "insert_sync" && id == "t1" { continue; }
                let before = rows(&s, "tunnels");
                let values = sent(id, "adjectiveBitmap", adjective);
                let result = match path {
                    "insert_sync" => s.seam.row_store().insert_sync("tunnels", values).map(|_| ()),
                    "upsert_sync" => s.seam.row_store().upsert_sync("tunnels", values, &["id".to_string()]).map(|_| ()),
                    _ => s.seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                        txn.row_store().upsert_sync("tunnels", values.clone(), &["id".to_string()]).map(|_| ())
                    }),
                };
                match result {
                    Err(StorageError::ConstraintViolation { detail }) => {
                        assert!(detail.contains("adjectiveBitmap") && detail.contains(field), "names the field");
                        assert!(!detail.contains(&adjective.to_string()), "names no value");
                    }
                    other => panic!("{adjective} {id} {path}: {other:?}"),
                }
                assert_eq!(rows(&s, "tunnels"), before, "{adjective} {id} {path}: nothing written");
            }
        }
    }
    // A tier value is admitted; a letter-case variant of the column is not.
    s.seam.row_store().upsert_sync("tunnels", sent("t1", "adjectiveBitmap", 32 << 6), &["id".to_string()]).unwrap();
    let before = rows(&s, "tunnels");
    assert!(matches!(s.seam.row_store().upsert_sync("tunnels", sent("t1", "AdjectiveBitmap", 8 << 6), &["id".to_string()]),
        Err(StorageError::ConstraintViolation { .. })));
    assert_eq!(rows(&s, "tunnels"), before);
}

#[test]
fn an_inbound_drawer_or_fact_with_a_trust_raw_above_6_is_refused_and_nothing_is_written() {
    let s = seam();
    for table in ["drawers", "kg_facts"] {
        let before = rows(&s, table);
        match s.seam.row_store().upsert_sync(table, sent("r1", "adjectiveBitmap", 9 << 18), &["id".to_string()]) {
            Err(StorageError::ConstraintViolation { detail }) => {
                assert!(detail.contains("adjectiveBitmap") && detail.contains("trust"), "{table}: names the field");
            }
            other => panic!("{table}: {other:?}"),
        }
        assert_eq!(rows(&s, table), before, "{table}: nothing written");
    }
}
