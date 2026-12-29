// codechi:test zit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use crate::support::ScratchDir;
use crate::dqs_support::*;
use persistence_kit::{SqliteStorage, Storage};

#[test]
fn old_shape_audit_table_reopens_with_double_quoted_strings_off() {
    let dir = ScratchDir::new("pk_dqs_audit");
    let path = dir.file();
    std::fs::copy(crate::historical_fixtures::fixture_path("OLD_SHAPE"), &path)
        .expect("copy the historical old-shape fixture");
    {
        let conn = raw_connection(&path);
        crate::historical_fixtures::assert_dqs(&conn, false, "old-shape consumer reopen");
    }

    let storage = SqliteStorage::new(sqlite_config(&path)).expect("open sqlite storage");
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).expect("upgrade old-shape audit");
    storage.open(&items_schema("pk-dqs-audit")).expect("reopen the upgraded estate");

    let conn = raw_connection(&path);
    let columns = first_column(&conn, "SELECT name FROM pragma_table_info('_storagekit_audit')");
    for column in ["physical_time", "logical_count", "node_id"] {
        assert!(columns.iter().any(|c| c == column), "column {column} missing: {columns:?}");
    }

    let mut stmt = conn
        .prepare(r#"SELECT "event_id", "physical_time", "logical_count", "node_id" FROM "_storagekit_audit" ORDER BY "event_id""#)
        .expect("prepare backfill read");
    let backfilled: Vec<(String, i64, i64, i64)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .expect("query backfill")
        .map(|r| r.expect("row"))
        .collect();
    assert_eq!(
        backfilled,
        vec![
            ("e0".to_owned(), 1_000_000_000_000, 3, 7),
            ("e1".to_owned(), 42, 1, 2),
        ],
        "the new columns are backfilled from the packed hlc"
    );

    let indices = first_column(
        &conn,
        r#"SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = '_storagekit_audit'"#,
    );
    for dropped in ["_storagekit_audit_row_hlc", "_storagekit_audit_hlc"] {
        assert!(!indices.iter().any(|i| i == dropped), "packed index {dropped} survived: {indices:?}");
    }
    for created in ["_storagekit_audit_row_chrono", "_storagekit_audit_chrono"] {
        assert!(indices.iter().any(|i| i == created), "chronological index {created} missing: {indices:?}");
    }

    drop_probe_column(&path, None);
    if let Some(reason) = probe_failure("reopened storage", &storage) {
        panic!("{reason}");
    }

    drop(stmt);
    conn.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_DQS_DML, false)
        .expect("disable DQS_DML on the DDL probe connection");
    conn.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_DQS_DDL, false)
        .expect("disable DQS_DDL on the DDL probe connection");
    conn.execute_batch(r#"ALTER TABLE "items" RENAME COLUMN "b" TO "b_renamed""#)
        .expect("rename after audit repair with DQS off");
    conn.execute_batch(r#"ALTER TABLE "items" DROP COLUMN "b_renamed""#)
        .expect("drop after audit repair with DQS off");
    conn.execute_batch("VACUUM").expect("vacuum after audit repair with DQS off");
}
