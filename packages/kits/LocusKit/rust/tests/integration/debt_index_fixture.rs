//! The SQLite estate the debt-index tests read: the integration pins in
//! `debt_index_tests` and the validation bench `debt_read_cost`. The
//! validation program includes this file through `#[path]`.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::kg_fact::KGFact;
use persistence_kit::sqlite_open_v2;
use rusqlite::{params_from_iter, types::Value, OpenFlags};

use crate::scratch::ScratchDir;

pub(crate) const NOW: i64 = 1_790_000_000;
pub(crate) const TEMPLATE: &str = "00000000-0000-4000-8000-000000000000";
pub(crate) const SPAN_MASK: i64 = 1 << 27;
pub(crate) const FACT_MASK: i64 = 1 << 14;

/// The SQLite file's path, and the scratch directory holding it and its
/// WAL/SHM siblings. The directory is removed when the guard drops.
pub(crate) struct TempDb {
    path: String,
    _scratch: ScratchDir,
}

/// A SQLite estate of `count` drawers and `count` facts, `owed_per_mille` of
/// each owed, one in fifty drawers tombstoned and one in ten facts retired. One
/// template row of each is written through the store; the rest are cloned from
/// it in SQL, so every row decodes as a real record.
///
/// The guard is the first element so that `let (db, store) = estate(..)`
/// declares it first and drops it last: the store closes before the directory.
pub(crate) fn estate(count: usize, owed_per_mille: usize) -> (TempDb, SqliteDrawerStore) {
    let scratch = ScratchDir::new("debt-index");
    let db = TempDb { path: scratch.file("debt_index.sqlite"), _scratch: scratch };
    {
        let seed = SqliteDrawerStore::from_path(&db.path, NOW, None, 5.0).expect("sqlite store");
        seed.add_drawer(&Drawer::new(TEMPLATE, "template drawer", "test-parent", "bench", NOW, "test-v1"), NOW).unwrap();
        seed.add_kg_fact(&KGFact::new(TEMPLATE.into(), "s".into(), "p".into(), "o".into(), String::new(), NOW)).unwrap();
    }
    let conn = sqlite_open_v2(&db.path, OpenFlags::default()).unwrap().unwrap();
    let columns = |table: &str| -> Vec<String> {
        let mut stmt = conn.prepare(&format!("PRAGMA table_info(\"{table}\")")).unwrap();
        stmt.query_map([], |r| r.get::<_, String>(1)).unwrap().map(Result::unwrap).collect()
    };
    let id = "printf('%08x-0000-4000-8000-%012x', abs(random()) % 4294967296, n.i)";
    let owed = format!("(n.i % 1000) < {owed_per_mille}");
    let drawer_exprs = |c: &str| match c {
        "id" => Some(id.to_string()),
        "content" => Some("t.content || ' ' || n.i".to_string()),
        "tombstonedAt" => Some("CASE WHEN n.i % 50 = 0 THEN '2026-01-02T00:00:00Z' END".to_string()),
        "operationalBitmap" => Some(format!("(t.operationalBitmap & ~{SPAN_MASK}) | CASE WHEN {owed} THEN 0 ELSE {SPAN_MASK} END")),
        _ => None,
    };
    let fact_exprs = |c: &str| match c {
        "id" => Some(id.to_string()),
        "adjectiveBitmap" => Some("CASE WHEN n.i % 10 = 0 THEN 16 ELSE t.adjectiveBitmap END".to_string()),
        "operationalBitmap" => Some(format!("(t.operationalBitmap & ~{FACT_MASK}) | CASE WHEN {owed} THEN 0 ELSE {FACT_MASK} END")),
        _ => None,
    };
    for (table, exprs) in [("drawers", &drawer_exprs as &dyn Fn(&str) -> Option<String>), ("kg_facts", &fact_exprs)] {
        let cols = columns(table);
        let sql = format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {count}) INSERT INTO \"{table}\" ({}) SELECT {} FROM \"{table}\" t, n WHERE t.id = '{TEMPLATE}'",
            cols.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", "),
            cols.iter().map(|c| exprs(c).unwrap_or_else(|| format!("t.\"{c}\""))).collect::<Vec<_>>().join(", "));
        conn.execute_batch(&sql).unwrap();
    }
    // The template rows are owed like any fresh row; settle them so the owed share is exactly the clones'.
    conn.execute_batch(&format!("UPDATE drawers SET operationalBitmap = operationalBitmap | {SPAN_MASK} WHERE id = '{TEMPLATE}'; \
        UPDATE kg_facts SET operationalBitmap = operationalBitmap | {FACT_MASK} WHERE id = '{TEMPLATE}';")).unwrap();
    drop(conn);
    let store = SqliteDrawerStore::from_path(&db.path, NOW, None, 5.0).expect("reopen");
    (db, store)
}

pub(crate) fn column(db: &TempDb, sql: &str, bindings: Vec<Value>, col: usize) -> Vec<String> {
    let conn = sqlite_open_v2(&db.path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap().unwrap();
    let mut stmt = conn.prepare(sql).unwrap();
    stmt.query_map(params_from_iter(bindings), |r| r.get::<_, Value>(col)).unwrap()
        .map(|v| match v.unwrap() { Value::Text(t) => t, Value::Integer(i) => i.to_string(), other => format!("{other:?}") })
        .collect()
}
