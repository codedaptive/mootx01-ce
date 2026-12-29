// codechi:test rit
//! The audit log's cursor read (`AuditLog::iterate(after, None, limit)`): a page of events strictly
//! after an HLC, in HLC order. Pinned: on SQLite the read walks `_storagekit_audit_chrono` from the
//! cursor and stops at the limit, with no sort of the log. The duty census and the anomaly sweep
//! fold the audit log a page at a time from a stored cursor, so without the index every page read
//! sorted every audit row.

use persistence_kit::audit_log::AuditEvent;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::Storage;
use substrate_types::hlc::HLC;
use uuid::Uuid;

struct TempDb(String);
impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{suffix}", self.0)); }
    }
}

fn event(i: i64) -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(), estate_uuid: Uuid::nil(), row_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 1_790_000_000_000 + i / 4, logical_count: (i % 4) as i32, node_id: 1 },
        verb: "capture".into(), before_adjective: None, before_operational: None, before_provenance: None,
        after_adjective: 0, after_operational: 0, after_provenance: 0, before_lattice_anchor: None,
        after_lattice_anchor: 0, before_lattice_qid: None, after_lattice_qid: 0, actor: "test".into(), reason: None,
    }
}

/// A SQLite storage holding `count` audit events: the first `seed` appended through the log, the
/// rest cloned from them in SQL with later HLCs.
fn storage_with_log(count: i64) -> (SqliteStorage, TempDb) {
    let db = TempDb(std::env::temp_dir().join(format!("audit_cursor_{}.db", Uuid::new_v4().simple())).to_string_lossy().into_owned());
    let storage = SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.0.clone(), busy_timeout_secs: 5.0 })).unwrap();
    storage.open(&SchemaDeclaration { kit_id: "AuditCursor".into(), version: 1, tables: Vec::new(), indices: Vec::new(), migrations: Vec::new() }).unwrap();
    let seed = count.min(8);
    storage.audit_log().append_batch((0..seed).map(event).collect()).unwrap();
    if count > seed {
        let conn = persistence_kit::sqlite_open_v2(&db.0, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed").unwrap();
        conn.execute_batch(&format!(
            "WITH RECURSIVE n(i) AS (SELECT {seed} UNION ALL SELECT i + 1 FROM n WHERE i < {last}) \
             INSERT INTO \"_storagekit_audit\" SELECT printf('%08x-0000-4000-8000-%012x', abs(random()) % 4294967296, n.i), \
             n.i, 1790000000000 + n.i / 4, n.i % 4, 1, a.\"estate_uuid\", printf('%08x-0000-4000-8000-%012x', abs(random()) % 4294967296, n.i), \
             a.\"verb\", a.\"before_adj\", a.\"before_op\", a.\"before_pv\", a.\"after_adj\", a.\"after_op\", a.\"after_pv\", \
             a.\"before_udc\", a.\"after_udc\", a.\"before_qid\", a.\"after_qid\", a.\"actor\", a.\"reason\" \
             FROM n, (SELECT * FROM \"_storagekit_audit\" LIMIT 1) a",
            last = count - 1)).unwrap();
    }
    (storage, db)
}

fn cursor_plan(db: &TempDb) -> Vec<String> {
    let conn = persistence_kit::sqlite_open_v2(&db.0, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("SQLite initialization must succeed").unwrap();
    let mut stmt = conn.prepare("EXPLAIN QUERY PLAN SELECT * FROM \"_storagekit_audit\" WHERE (\"physical_time\", \"logical_count\", \"node_id\") > (?1, ?2, ?3) \
        ORDER BY \"physical_time\" ASC, \"logical_count\" ASC, \"node_id\" ASC LIMIT 512").unwrap();
    stmt.query_map(rusqlite::params![1_790_000_000_000i64, 0i64, 1i64], |r| r.get::<_, String>(3)).unwrap().map(Result::unwrap).collect()
}

#[test]
fn the_cursor_read_walks_the_chronological_index() {
    let (storage, db) = storage_with_log(2_000);
    let plan = cursor_plan(&db);
    assert!(plan.iter().any(|d| d.contains("_storagekit_audit_chrono")), "plan: {plan:?}");
    assert!(!plan.iter().any(|d| d.contains("TEMP B-TREE")), "no sort: {plan:?}");
    // The pages chain: each starts strictly after the last event of the one before.
    let first = storage.audit_log().iterate(None, None, 512).unwrap();
    let second = storage.audit_log().iterate(Some(first.last().unwrap().hlc), None, 512).unwrap();
    assert_eq!((first.len(), second.len()), (512, 512));
    let key = |h: &HLC| (h.physical_time, h.logical_count, h.node_id);
    assert!(key(&second[0].hlc) > key(&first[511].hlc));
    assert!(first.windows(2).chain(second.windows(2)).all(|w| key(&w[0].hlc) < key(&w[1].hlc)));
}
