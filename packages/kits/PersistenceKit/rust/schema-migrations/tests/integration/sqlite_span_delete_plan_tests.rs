use std::collections::BTreeMap;

use crate::common::{sqlite_at::sqlite_at, ScratchDir};
use persistence_kit::{
    ColumnDeclaration, IndexDeclaration, IsolationLevel, Migration, SchemaDeclaration,
    SchemaOperation, Storage, TableDeclaration, TypedValue,
};
use rusqlite::{Connection, OpenFlags};
use uuid::Uuid;

const LOOKUP: &str = r#"SELECT "id" FROM "vectors" WHERE ("item_id" = ? AND "model_id" = ? AND "kind" = ? AND "generation" = ?)"#;
const FOUR_COLUMN: &str = "idx_vectors_item_model_kind_generation";

fn index(name: &str, columns: &[&str]) -> IndexDeclaration {
    IndexDeclaration::new(name, "vectors", columns.iter().map(|s| (*s).to_string()).collect())
}

fn schema(version: i32) -> SchemaDeclaration {
    let table = TableDeclaration::new(
        "vectors",
        vec![
            ColumnDeclaration::uuid("id"),
            ColumnDeclaration::text("item_id"),
            ColumnDeclaration::int("vector_index"),
            ColumnDeclaration::text("model_id"),
            ColumnDeclaration::text("model_version"),
            ColumnDeclaration::int("kind"),
            ColumnDeclaration::int("dim"),
            ColumnDeclaration::blob("payload"),
            ColumnDeclaration::float("scale").nullable(),
            ColumnDeclaration::timestamp("filed_at"),
            ColumnDeclaration::json("ext").nullable(),
            ColumnDeclaration::int("generation").with_default(TypedValue::Int(0)),
        ],
        vec!["id".into()],
    ).with_unique_constraints(vec![vec!["item_id".into(), "vector_index".into(), "model_id".into(), "generation".into()]]);
    let mut indices = vec![
        index("idx_vectors_item", &["item_id"]),
        index("idx_vectors_model_item", &["model_id", "item_id"]),
        index("idx_vectors_filed_at_item", &["filed_at", "item_id"]),
        index("idx_vectors_model_generation", &["model_id", "generation"]),
    ];
    let mut declaration = SchemaDeclaration::new("pk_span_delete_plan_rust", version, vec![table]);
    if version == 2 {
        let added = index(FOUR_COLUMN, &["item_id", "model_id", "kind", "generation"]);
        indices.push(added.clone());
        declaration = declaration.with_migrations(vec![Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::AddIndex(added)],
        }]);
    }
    declaration.with_indices(indices)
}

fn plant_stats(path: &str, after: bool) {
    let conn = persistence_kit::sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
        .expect("initialize SQLite").expect("open read-write");
    conn.execute_batch("ANALYZE").expect("analyze");
    let mut stats = vec![
        ("idx_vectors_item", "10000 1000"),
        ("idx_vectors_model_item", "10000 1000 1000"),
        ("idx_vectors_filed_at_item", "10000 1000 1000"),
        ("idx_vectors_model_generation", "10000 100 1"),
        ("sqlite_autoindex_vectors_1", "10000 1"),
        ("sqlite_autoindex_vectors_2", "10000 1000 1 1 1"),
    ];
    if after {
        stats.push((FOUR_COLUMN, "10000 1000 1000 1000 1000"));
    }
    let count: i64 = conn.query_row("SELECT count(*) FROM sqlite_stat1 WHERE tbl = 'vectors'", [], |row| row.get(0)).expect("count stats");
    assert_eq!(count, if after { 7 } else { 6 }, "each vectors index must have a planted statistic");
    for (name, stat) in stats {
        assert_eq!(conn.execute("UPDATE sqlite_stat1 SET stat = ?1 WHERE tbl = 'vectors' AND idx = ?2", [stat, name]).expect("plant statistic"), 1, "{name}");
    }
}

fn explain(path: &str) -> String {
    let conn: Connection = persistence_kit::sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("initialize SQLite").expect("open read-only");
    let mut statement = conn.prepare(&format!("EXPLAIN QUERY PLAN {LOOKUP}")).expect("prepare explain");
    let mut rows = statement.raw_query();
    let mut details = Vec::new();
    while let Some(row) = rows.next().expect("explain row") {
        details.push(row.get::<_, String>(3).expect("explain detail"));
    }
    details.join("; ")
}

#[test]
fn sqlite_span_delete_plan_lookup_uses_four_column_index() {
    let scratch = ScratchDir::new("pk_span_delete_plan");
    let path = scratch.file("estate.sqlite");
    let storage = sqlite_at(&path);
    storage.open(&schema(1)).expect("open v1");
    storage.transaction(IsolationLevel::Serializable, &mut |transaction| {
        let rows = transaction.row_store();
        for n in 0..10_000 {
            let values = BTreeMap::from([
                ("id".into(), TypedValue::Uuid(Uuid::new_v4())),
                ("item_id".into(), TypedValue::Text(format!("item-{}", n % 100))),
                ("vector_index".into(), TypedValue::Int(n)),
                ("model_id".into(), TypedValue::Text(format!("model-{}", n % 5))),
                ("model_version".into(), TypedValue::Text("1".into())),
                ("kind".into(), TypedValue::Int(n % 4)),
                ("dim".into(), TypedValue::Int(1)),
                ("payload".into(), TypedValue::Blob(vec![0])),
                ("filed_at".into(), TypedValue::Timestamp(0)),
                ("generation".into(), TypedValue::Int(n % 3)),
            ]);
            rows.insert("vectors", values)?;
        }
        Ok(())
    }).expect("insert vectors");
    storage.close().expect("close v1");
    drop(storage);
    plant_stats(&path, false);
    let before = explain(&path);
    println!("PLAN before: {before}");
    assert!(before.contains("idx_vectors_model_generation"), "planted statistics did not take effect: {before}");

    let storage = sqlite_at(&path);
    crate::admitted::sqlite(&storage, &schema(2)).expect("migrate v2 through ladder");
    storage.close().expect("close v2");
    drop(storage);
    plant_stats(&path, true);
    let after = explain(&path);
    println!("PLAN after: {after}");
    assert!(after.contains(FOUR_COLUMN), "four-column index not selected: {after}");
}
