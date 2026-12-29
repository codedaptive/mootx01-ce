//! Schema declaration + live ICU PostgreSQL catalog/planner + actual RowStore.
//! The EXPLAIN statements come from the SELECT the server observed RowStore run.

use std::collections::BTreeMap;
use crate::common::{pg_base_url, TestDatabase};
use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, ColumnType, EstateCacheConfig,
    EstateConfiguration, GeneratedColumn, GeneratedExpression, IndexCollation,
    IndexDeclaration, OrderClause, PostgresStorage, SchemaDeclaration, Storage,
    StoragePredicate, StorageRow, TableDeclaration, TypedValue,
};
use uuid::Uuid;

const COLLATED: &str = "CREATE INDEX idx_items ON moot.items USING btree (k COLLATE \"C\", n, g COLLATE \"C\")";
const UNCOLLATED: &str = "CREATE INDEX idx_items ON moot.items USING btree (k, n, g)";

fn schema(collated: bool) -> SchemaDeclaration {
    let mut index = IndexDeclaration::new("idx_items", "items", vec!["k".into(), "n".into(), "g".into()]);
    if collated { index = index.with_collation(IndexCollation::ByteOrder); }
    SchemaDeclaration::new("LiveIndexCollation", 1, vec![
        TableDeclaration::new("items", vec![ColumnDeclaration::text("k"), ColumnDeclaration::int("n")], vec![])
            .with_generated_columns(vec![GeneratedColumn::new("g", ColumnType::Text, GeneratedExpression::Column("k".into()))]),
    ]).with_indices(vec![index])
}

fn storage(db: &TestDatabase, estate_id: Uuid) -> PostgresStorage {
    let mut config = EstateConfiguration::new(estate_id, BackendConfiguration::Postgresql {
        connection_string: db.url().to_string(), pool_size: 1,
        connection_timeout_secs: 5.0, idle_timeout_secs: 30.0,
    });
    config.cache_config = EstateCacheConfig::disabled();
    PostgresStorage::new(config).expect("connect live PostgreSQL")
}

fn fixture(test: &str, collated: bool) -> Option<(TestDatabase, PostgresStorage, postgres::Client, Uuid)> {
    let base = pg_base_url(test)?;
    let db = TestDatabase::create_icu(&base);
    let mut raw = postgres::Client::connect(db.url(), postgres::NoTls).expect("raw catalog connection");
    let locale: String = raw.query_one(
        "SELECT string_agg(x, ',' ORDER BY x) FROM (VALUES ('B'),('a'),('z'),('é')) t(x)", &[],
    ).expect("ICU locale guard").get(0);
    assert_eq!(locale, "a,B,é,z", "fixture must distinguish ICU from byte ordering");
    let estate_id = Uuid::new_v4();
    let subject = storage(&db, estate_id);
    subject.open(&schema(collated)).expect("open declared schema and index");
    Some((db, subject, raw, estate_id))
}

fn index_definition(raw: &mut postgres::Client) -> String {
    let rows = raw.query(
        "SELECT indexdef FROM pg_indexes WHERE schemaname='moot' AND tablename='items' AND indexname='idx_items'", &[],
    ).expect("read live index definition");
    assert_eq!(rows.len(), 1);
    rows[0].get(0)
}

/// The test owns its database, so no other store can race this completed query.
/// pg_stat_activity retains the actual statement (including placeholders).
fn observed_row_store_sql(raw: &mut postgres::Client) -> String {
    let rows = raw.query(r#"
        SELECT query FROM pg_stat_activity
        WHERE datname=current_database() AND pid<>pg_backend_pid()
          AND left(query,6)='SELECT' AND position('FROM "items"' in query)>0
        ORDER BY query_start DESC LIMIT 1
    "#, &[]).expect("observe the completed RowStore statement");
    assert_eq!(rows.len(), 1, "the real RowStore SELECT must be observable");
    rows[0].get(0)
}

fn plan(raw: &mut postgres::Client, sql: &str) -> Vec<String> {
    raw.query(sql, &[]).expect("EXPLAIN the observed statement").iter().map(|r| r.get(0)).collect()
}

fn assert_index_scan(plan: &[String]) {
    assert!(plan.iter().any(|line| line.contains("Index Scan using idx_items") || line.contains("Index Only Scan using idx_items")),
        "the declared byte-order index must serve the observed RowStore statement: {plan:?}");
}

fn keys(rows: &[StorageRow]) -> Vec<&str> {
    rows.iter().map(|row| match row.get("k") {
        Some(TypedValue::Text(value)) => value.as_str(), other => panic!("expected text key, got {other:?}"),
    }).collect()
}

#[test]
fn live_byte_order_index_collates_only_declared_text_keys() {
    let Some((_db, subject, mut raw, _)) = fixture("live_byte_order_index_collates_only_declared_text_keys", true) else { return };
    assert_eq!(index_definition(&mut raw), COLLATED);
    subject.row_store().insert("items", BTreeMap::from([
        ("k".into(), TypedValue::Text("é".into())), ("n".into(), TypedValue::Int(7)),
    ])).expect("RowStore insert");
    let rows = subject.row_store().query("items", None, &[], None, None).expect("read generated text");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("k"), Some(&TypedValue::Text("é".into())));
    assert_eq!(rows[0].get("n"), Some(&TypedValue::Int(7)));
    assert_eq!(rows[0].get("g"), Some(&TypedValue::Text("é".into())));
    subject.close().expect("close storage");
}

#[test]
fn live_row_store_range_and_order_use_byte_order_index() {
    let Some((_db, subject, mut raw, _)) = fixture("live_row_store_range_and_order_use_byte_order_index", true) else { return };
    raw.batch_execute("INSERT INTO moot.items (k,n) SELECT 'key-' || lpad(i::text,5,'0'), i FROM generate_series(0,9999) i; ANALYZE moot.items")
        .expect("seed ten thousand indexed rows and collect planner statistics");
    let range = StoragePredicate::And(vec![
        StoragePredicate::Gte(Column::new("items", "k"), TypedValue::Text("key-05000".into())),
        StoragePredicate::Lt(Column::new("items", "k"), TypedValue::Text("key-05010".into())),
    ]);
    let order = [OrderClause::ascending(Column::new("items", "k"))];
    let rows = subject.row_store().query("items", Some(&range), &order, None, None).expect("RowStore range");
    assert_eq!(keys(&rows), ["key-05000", "key-05001", "key-05002", "key-05003", "key-05004",
                             "key-05005", "key-05006", "key-05007", "key-05008", "key-05009"]);
    let range_sql = observed_row_store_sql(&mut raw);
    raw.batch_execute(&format!("SET search_path TO moot, public; PREPARE inspected_range(text,text) AS {range_sql}"))
        .expect("prepare actual RowStore range with its original parameter types");
    assert_index_scan(&plan(&mut raw, "EXPLAIN (COSTS OFF) EXECUTE inspected_range('key-05000','key-05010')"));

    let ordered = subject.row_store().query("items", None, &order, Some(10), None).expect("RowStore ORDER BY");
    assert_eq!(keys(&ordered), ["key-00000", "key-00001", "key-00002", "key-00003", "key-00004",
                                "key-00005", "key-00006", "key-00007", "key-00008", "key-00009"]);
    let order_sql = observed_row_store_sql(&mut raw);
    assert_index_scan(&plan(&mut raw, &format!("EXPLAIN (COSTS OFF) {order_sql}")));
    subject.close().expect("close storage");
}

#[test]
fn live_uncollated_index_definition_is_unchanged() {
    let Some((_db, subject, mut raw, _)) = fixture("live_uncollated_index_definition_is_unchanged", false) else { return };
    assert_eq!(index_definition(&mut raw), UNCOLLATED);
    subject.close().expect("close storage");
}

#[test]
fn live_same_name_reopen_does_not_rewrite_index() {
    let Some((db, subject, mut raw, estate_id)) = fixture("live_same_name_reopen_does_not_rewrite_index", false) else { return };
    assert_eq!(index_definition(&mut raw), UNCOLLATED);
    subject.close().expect("close original storage");
    let reopened = storage(&db, estate_id);
    reopened.open(&schema(true)).expect("reopen with same-name collated declaration");
    assert_eq!(index_definition(&mut raw), UNCOLLATED);
    reopened.close().expect("close reopened storage");
}
