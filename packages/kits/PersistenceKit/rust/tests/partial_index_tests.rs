// codechi:test zit
//! `IndexDeclaration::predicate`: a partial index. Pinned:
//!   1. The predicate renders with literals (DDL cannot bind), one fixed
//!      spelling shared by both SQL dialects and by the Swift port.
//!   2. SQLite creates the index with that WHERE clause, on open, and a repeat
//!      open is a no-op.
//!   3. A query whose WHERE carries the index's terms, values bound as
//!      parameters the way PersistenceKit compiles them, is answered from the
//!      partial index; reads return the same rows as without it.
//!   4. A predicate an index cannot hold is refused, not silently dropped.
//!   5. `StoragePredicate::Literal` renders with literals, and a count written
//!      that way reads the partial index alone (no table column in its
//!      bytecode) where the bound form re-checks the table row; both backends
//!      count the same rows. (The compiled SQL and its empty bindings are
//!      pinned in `sqlite/literal_predicate_tests.rs`.)

use std::collections::BTreeMap;

use persistence_kit::schema::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{layout_signature_text, OrderClause, OrderDirection, Storage, StoragePredicate as P};
use uuid::Uuid;

struct TempDb(String);
impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{suffix}", self.0)); }
    }
}

fn held() -> P {
    P::And(vec![
        P::Gte(Column::new("facts", "state"), TypedValue::Int(16)),
        P::BitmaskAll { column: Column::new("facts", "flags"), mask: 1 << 14 },
    ])
}

fn schema() -> SchemaDeclaration {
    SchemaDeclaration {
        kit_id: "PartialKit".into(),
        version: 1,
        tables: vec![TableDeclaration {
            name: "facts".into(),
            columns: vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("state"),
                ColumnDeclaration::bitmap("flags"), ColumnDeclaration::text("note")],
            primary_key: vec!["id".into()],
            unique_constraints: Vec::new(),
            generated_columns: Vec::new(),
            append_only: false,
            hashable: false,
        }],
        indices: vec![IndexDeclaration::new("idx_facts_held", "facts", vec!["state".into(), "id".into()]).with_predicate(held())],
        migrations: Vec::new(),
    }
}

#[test]
fn rendering() {
    assert_eq!(schema().indices[0].predicate_sql().unwrap().as_deref(),
        Some(r#"("state" >= 16 AND ("flags" & 16384) = 16384)"#));
    let mixed = IndexDeclaration::new("i", "t", vec!["a".into()]).with_predicate(P::Or(vec![
        P::Eq(Column::new("t", "name"), TypedValue::Text("o'brien".into())),
        P::IsNull(Column::new("t", "gone")),
        P::BitmaskNone { column: Column::new("t", "flags"), mask: 3 },
        P::Lt(Column::new("t", "n"), TypedValue::Int(-2)),
    ]));
    assert_eq!(mixed.predicate_sql().unwrap().as_deref(),
        Some(r#"("name" = 'o''brien' OR "gone" IS NULL OR ("flags" & 3) = 0 OR "n" < -2)"#));
    assert_eq!(IndexDeclaration::new("i", "t", vec!["a".into()]).predicate_sql().unwrap(), None);
    assert!(IndexDeclaration::new("i", "t", vec!["a".into()])
        .with_predicate(P::In(Column::new("t", "a"), vec![TypedValue::Int(1)])).predicate_sql().is_err());
    assert!(IndexDeclaration::new("i", "t", vec!["a".into()])
        .with_predicate(P::Eq(Column::new("t", "a; DROP"), TypedValue::Int(1))).predicate_sql().is_err());
}

#[test]
fn sqlite_uses_the_partial_index() {
    let db = TempDb(std::env::temp_dir().join(format!("partial_index_{}.db", Uuid::new_v4().simple())).to_string_lossy().into_owned());
    {
        let storage = SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: db.0.clone(), busy_timeout_secs: 5.0 })).unwrap();
        storage.open(&schema()).unwrap();
        storage.open(&schema()).unwrap();
        let rows = storage.row_store();
        for i in 0..300 {
            let held = i % 100 == 0;
            rows.insert("facts", BTreeMap::from([
                ("id".to_string(), TypedValue::Text(format!("f{i:03}"))),
                ("state".to_string(), TypedValue::Int(if held || i % 3 == 0 { 16 } else { 0 })),
                ("flags".to_string(), TypedValue::Bitmap(if held { 1 << 14 } else { 0 })),
                ("note".to_string(), TypedValue::Text("n".into())),
            ])).unwrap();
        }
        let order = [OrderClause::new(Column::new("facts", "id"), OrderDirection::Ascending)];
        let found: Vec<String> = rows.query("facts", Some(&held()), &order, Some(10), None).unwrap().iter()
            .filter_map(|r| match r.get("id") { Some(TypedValue::Text(id)) => Some(id.clone()), _ => None }).collect();
        assert_eq!(found, vec!["f000", "f100", "f200"]);
        assert_eq!(rows.count("facts", Some(&held())).unwrap(), 3);
        storage.close().unwrap();
    }
    let conn = persistence_kit::sqlite_open_v2(&db.0, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("SQLite initialization must succeed").unwrap();
    let ddl: String = conn.query_row("SELECT sql FROM sqlite_master WHERE name = 'idx_facts_held'", [], |r| r.get(0)).unwrap();
    assert_eq!(ddl, r#"CREATE INDEX "idx_facts_held" ON "facts" ("state", "id") WHERE ("state" >= 16 AND ("flags" & 16384) = 16384)"#);
    let mut stmt = conn.prepare(r#"EXPLAIN QUERY PLAN SELECT "id" FROM "facts" WHERE ("state" >= ?1 AND ("flags" & ?2) = ?3) ORDER BY "id" ASC LIMIT 10"#).unwrap();
    let plan: Vec<String> = stmt.query_map(rusqlite::params![16i64, 1i64 << 14, 1i64 << 14], |r| r.get::<_, String>(3)).unwrap()
        .map(Result::unwrap).collect();
    assert!(plan.iter().any(|d| d.contains("idx_facts_held")), "plan: {plan:?}");
}

#[test]
fn signature_carries_the_partial_predicate() {
    assert!(layout_signature_text(&schema()).contains(
        "index=idx_facts_held table=facts cols=state,id unique=0 where=(\"state\" >= 16 AND (\"flags\" & 16384) = 16384)\n"));
    let mut full = schema();
    full.indices = vec![IndexDeclaration::new("idx_facts_held", "facts", vec!["state".into(), "id".into()])];
    assert!(layout_signature_text(&full).contains("index=idx_facts_held table=facts cols=state,id unique=0\n"));
}

#[test]
fn literal_count_is_index_only() {
    let literal = P::Literal(Box::new(held()));
    let rendered = r#"("state" >= 16 AND ("flags" & 16384) = 16384)"#;
    assert_eq!(literal.literal_sql().unwrap(), rendered);
    assert!(P::Literal(Box::new(P::In(Column::new("facts", "id"), vec![TypedValue::Int(1)]))).literal_sql().is_err());

    let db = TempDb(std::env::temp_dir().join(format!("partial_index_{}.db", Uuid::new_v4().simple())).to_string_lossy().into_owned());
    {
        let storage = SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: db.0.clone(), busy_timeout_secs: 5.0 })).unwrap();
        let memory = InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory));
        storage.open(&schema()).unwrap();
        memory.open(&schema()).unwrap();
        for i in 0..300 {
            let held = i % 100 == 0;
            let values = BTreeMap::from([
                ("id".to_string(), TypedValue::Text(format!("f{i:03}"))),
                ("state".to_string(), TypedValue::Int(if held || i % 3 == 0 { 16 } else { 0 })),
                ("flags".to_string(), TypedValue::Bitmap(if held { 1 << 14 } else { 0 })),
                ("note".to_string(), TypedValue::Text("n".into())),
            ]);
            storage.row_store().insert("facts", values.clone()).unwrap();
            memory.row_store().insert("facts", values).unwrap();
        }
        assert_eq!(storage.row_store().count("facts", Some(&literal)).unwrap(), 3);
        assert_eq!(memory.row_store().count("facts", Some(&literal)).unwrap(), 3);
        storage.close().unwrap();
    }
    let conn = persistence_kit::sqlite_open_v2(&db.0, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("SQLite initialization must succeed").unwrap();
    let root = |name: &str| -> i64 {
        conn.query_row("SELECT rootpage FROM sqlite_master WHERE name = ?1", [name], |r| r.get(0)).unwrap()
    };
    // The EXPLAIN bytecode of `sql`: whether the index is opened, and how many
    // `Column` reads hit a cursor opened on the table itself.
    let bytecode = |sql: &str, binds: &[i64]| -> (bool, usize) {
        let mut stmt = conn.prepare(&format!("EXPLAIN {sql}")).unwrap();
        let ops: Vec<(String, i64, i64)> = stmt
            .query_map(rusqlite::params_from_iter(binds.iter()), |r| Ok((r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap().map(Result::unwrap).collect();
        let table_cursors: Vec<i64> = ops.iter().filter(|o| o.0 == "OpenRead" && o.2 == root("facts")).map(|o| o.1).collect();
        (ops.iter().any(|o| o.0 == "OpenRead" && o.2 == root("idx_facts_held")),
         ops.iter().filter(|o| o.0 == "Column" && table_cursors.contains(&o.1)).count())
    };
    let literal_count = bytecode(&format!(r#"SELECT COUNT(*) FROM "facts" WHERE ({rendered})"#), &[]);
    assert!(literal_count.0 && literal_count.1 == 0, "literal: {literal_count:?}");
    let bound_count = bytecode(r#"SELECT COUNT(*) FROM "facts" WHERE ("state" >= ?1 AND ("flags" & ?2) = ?3)"#, &[16, 1 << 14, 1 << 14]);
    assert!(bound_count.0 && bound_count.1 > 0, "bound: {bound_count:?}");
}
