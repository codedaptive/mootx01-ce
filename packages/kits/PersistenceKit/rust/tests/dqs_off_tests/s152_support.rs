//! Setup for the S-152 premise probes: the stored index DDL and the routed DQS-off reopen check.

use super::*;

// S-152 premise probes (pk-historical-fixtures-shared). A historical index is written with double-quoted
// strings on, then the file is reopened through the production routed open, which is DQS off before the
// first statement. The probes check that the stored DDL loads and that schema reload, reads, writes,
// integrity_check and REINDEX all work on that connection. They use the shared SQL source, so the bytes
// they build are the bytes the fixtures are built from.

/// The stored index DDL a fixture writes for the chronological index, byte for byte.
pub(super) const STORED_CHRONO_DDL: &str = r#"CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id")"#;
/// The stored index DDL a fixture writes for the row chronological index, byte for byte.
pub(super) const STORED_ROW_CHRONO_DDL: &str = r#"CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id")"#;

/// What the premise expects from `PRAGMA integrity_check` before REINDEX.
#[derive(Clone, Copy)]
pub(super) enum IntegrityBeforeReindex {
    /// The index agrees with the table: no split column was added after the index existed.
    Ok,
    /// The index was built before the split columns and completed after them. Its literal entries disagree
    /// with the rows, so integrity_check reports a mismatch. This is the expected stale state, not a failure of the premise.
    Mismatch,
}

/// The S-152 premise on the linked engine. `path` holds a historical shape written with DQS on. The routed
/// reopen runs first, with DQS off, and then every operation a repair or an ordinary open uses runs on it.
pub(super) fn s152_routed_dqs_off_reopen(path: &str, expected_rows: i64, integrity: IntegrityBeforeReindex) {
    let conn = raw_connection(path);
    crate::historical_fixtures::assert_dqs(&conn, false, "the fresh routed reopen");
    println!("S-152 linked engine: {}", crate::historical_fixtures::engine_identity(&conn));

    let objects: i64 = conn
        .query_row("SELECT COUNT(*) FROM sqlite_master", [], |r| r.get(0))
        .expect("schema reload with DQS off");
    assert!(objects >= 3, "the schema must reload with its tables and indices; got {objects} objects");

    for (name, ddl) in [
        ("_storagekit_audit_chrono", STORED_CHRONO_DDL),
        ("_storagekit_audit_row_chrono", STORED_ROW_CHRONO_DDL),
    ] {
        let stored: String = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'index' AND name = ?1",
                rusqlite::params![name],
                |r| r.get(0),
            )
            .expect("the stored index DDL");
        assert_eq!(stored, ddl, "the stored DDL of {name} is retained byte for byte");
    }

    let rows: i64 = conn
        .query_row(r#"SELECT COUNT(*) FROM "_storagekit_audit""#, [], |r| r.get(0))
        .expect("read the table with DQS off");
    assert_eq!(rows, expected_rows, "the fixture's rows");
    let through_index: i64 = conn
        .query_row(
            r#"SELECT COUNT(*) FROM "_storagekit_audit" INDEXED BY "_storagekit_audit_chrono""#,
            [],
            |r| r.get(0),
        )
        .expect("read through the chronological index with DQS off");
    assert_eq!(through_index, expected_rows, "the index read sees the same rows");

    let inserted = conn
        .execute(
            r#"INSERT INTO "_storagekit_audit"
               ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
               VALUES ('premise-write', 0, 'estate', 'premise', 'insert', 0, 0, 0, 0, 0, 'tester')"#,
            [],
        )
        .expect("insert with DQS off");
    assert_eq!(inserted, 1);
    let updated = conn
        .execute(
            r#"UPDATE "_storagekit_audit" SET "actor" = 'premise' WHERE rowid = (SELECT MIN(rowid) FROM "_storagekit_audit")"#,
            [],
        )
        .expect("update with DQS off");
    assert_eq!(updated, 1);

    let before: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .expect("integrity_check with DQS off");
    println!("S-152 integrity_check before REINDEX: {before}");
    match integrity {
        IntegrityBeforeReindex::Ok => assert_eq!(before, "ok", "an index that agrees with its table passes integrity_check"),
        IntegrityBeforeReindex::Mismatch => assert_ne!(
            before, "ok",
            "a stale-completed index must report its mismatch; a pass here would mean the stale entries were not read"
        ),
    }

    conn.execute_batch(r#"REINDEX "_storagekit_audit_chrono"; REINDEX "_storagekit_audit_row_chrono";"#)
        .expect("REINDEX both chronological indices with DQS off");
    let after: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .expect("integrity_check after REINDEX");
    assert_eq!(after, "ok", "integrity_check passes after REINDEX");
    let rows_after: i64 = conn
        .query_row(r#"SELECT COUNT(*) FROM "_storagekit_audit""#, [], |r| r.get(0))
        .expect("read after REINDEX");
    assert_eq!(rows_after, expected_rows + 1, "the write is visible after REINDEX");

    crate::historical_fixtures::assert_dqs(&conn, false, "after the premise probe");
}
