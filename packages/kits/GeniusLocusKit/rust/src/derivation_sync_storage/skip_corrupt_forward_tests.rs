// codechi:test rit
// derivation_sync_storage/skip_corrupt_forward_tests.rs — the lenient-scan
// forward test of DerivedRowStore.

//! `DerivedRowStore` forwards `query_skip_corrupt` to the base store, so a
//! SQLite estate behind the derivation sync storage skips one unreadable
//! row and returns the rest (PERSISTENCEKIT_SPEC § lenient scan).
use super::DerivationSyncStorage;
use persistence_kit::*;
use std::sync::Arc;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use uuid::Uuid;

#[test]
fn derived_row_store_forwards_the_lenient_scan() {
    // Held for the whole test: the database and its sidecars go on pass
    // and on panic.
    let scratch = crate::test_scratch::ScratchDir::new("skip-forward");
    let path = scratch.file("estate.sqlite");
    let schema = SchemaDeclaration::new("SkipForwardTest", 1, vec![TableDeclaration::new(
        "items",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::timestamp("ts")],
        vec!["id".to_string()],
    )]);
    let config = || EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
    );
    SqliteStorage::new(config()).expect("create").open(&schema).expect("schema");
    {
        // A 5-digit year the timestamp reader refuses, written past the
        // writer's clamp, between two readable rows.
        let conn = persistence_kit::encryption::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
            .expect("SQLite initialisation refused")
            .expect("open");
        for (id, ts) in [
            ("r1", "2024-01-15T10:00:00.000Z"),
            ("r2", "+58432-12-25T03:04:25.000Z"),
            ("r3", "2024-03-20T08:30:00.000Z"),
        ] {
            conn.execute("INSERT INTO \"items\" (\"id\", \"ts\") VALUES (?, ?)", rusqlite::params![id, ts])
                .expect("insert");
        }
    }
    let base = SqliteStorage::new(config()).expect("reopen");
    base.open(&schema).expect("schema");
    let derived = DerivationSyncStorage::with_source_access(Arc::new(base), Arc::new(|_, _| Ok(true)));
    let (projected, projected_skipped) = derived
        .row_store()
        .query_projected_skip_corrupt("items", &["id", "ts"], None, &[], None, None)
        .expect("projected lenient scan");
    assert_eq!((projected.len(), projected_skipped), (2, 1), "the projected scan skips the same row");
    let (rows, skipped) = derived
        .row_store()
        .query_skip_corrupt("items", None, &[], None, None)
        .expect("lenient scan");
    let mut ids: Vec<String> = rows
        .iter()
        .filter_map(|r| match r.get("id") { Some(TypedValue::Text(s)) => Some(s.clone()), _ => None })
        .collect();
    ids.sort();
    assert_eq!(ids, vec!["r1".to_string(), "r3".to_string()], "the readable rows come back");
    assert_eq!(skipped, 1, "the unreadable row is counted");
}
