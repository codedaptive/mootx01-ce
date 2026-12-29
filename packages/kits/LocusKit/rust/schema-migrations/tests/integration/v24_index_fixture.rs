use std::collections::{BTreeMap, BTreeSet};
use locus_kit::schema;
use persistence_kit::predicate::OrderClause;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::types::{Column, ColumnType, TypedValue};
use persistence_kit::{sqlite_open_v2, Storage};
use rusqlite::OpenFlags;

pub(super) type Rows = BTreeMap<String, Vec<BTreeMap<String, TypedValue>>>;
const NOW: i64 = 1_700_000_000_000;
const OLD: [&str; 3] = [
    "idx_drawers_span_debt", "idx_kg_facts_vector_debt", "idx_kg_facts_vector_holders",
];
const KEPT: [&str; 6] = [
    "idx_drawers_span_debt_bytes", "idx_kg_facts_vector_debt_bytes",
    "idx_kg_facts_vector_holders_bytes", "idx_drawers_active_id_bytes",
    "idx_drawers_span_debt_count", "idx_kg_facts_vector_debt_count",
];
const LEGACY: [(&str, &str, &str); 3] = [
    ("idx_drawers_span_debt", "drawers", r#"("tombstonedAt", "id") WHERE ("tombstonedAt" IS NULL AND "content" != '' AND ("operationalBitmap" & 134217728) = 0)"#),
    ("idx_kg_facts_vector_debt", "kg_facts", r#"("id") WHERE ("g_state_cluster" < 16 AND ("operationalBitmap" & 16384) = 0)"#),
    ("idx_kg_facts_vector_holders", "kg_facts", r#"("g_state_cluster", "id") WHERE ("g_state_cluster" >= 16 AND ("operationalBitmap" & 16384) = 16384)"#),
];
pub(super) const PG_CATALOG: &str = "SELECT indexname::text FROM pg_indexes WHERE schemaname = 'moot' ORDER BY indexname";

pub(super) fn schema_23() -> SchemaDeclaration {
    let mut declaration = schema::schema();
    declaration.version = 23;
    declaration.migrations.clear();
    declaration
}

pub(super) fn legacy_ddl(prefix: &str) -> Vec<String> {
    LEGACY.iter().map(|(name, table, suffix)| {
        format!("CREATE INDEX \"{name}\" ON {prefix}\"{table}\" {suffix}")
    }).collect()
}

pub(super) fn seed(storage: &dyn Storage) {
    let declaration = schema::schema();
    for (table_name, count) in [("drawers", 3), ("kg_facts", 2)] {
        let table = declaration.tables.iter().find(|table| table.name == table_name).unwrap();
        for index in 0..count {
            let mut row = BTreeMap::new();
            for column in &table.columns {
                let value = if column.nullable { TypedValue::Null }
                    else if let Some(value) = &column.default_value { value.clone() }
                    else { match column.column_type {
                        ColumnType::Text => TypedValue::Text(String::new()),
                        ColumnType::Int => TypedValue::Int(0),
                        ColumnType::Bitmap => TypedValue::Bitmap(0),
                        ColumnType::Timestamp => TypedValue::Timestamp(NOW),
                        _ => panic!("unexpected fixture column {}", column.name),
                    }};
                row.insert(column.name.clone(), value);
            }
            row.insert("id".into(), TypedValue::Text(format!("00000000-0000-4000-8000-00000000000{index}")));
            if table_name == "drawers" {
                row.insert("content".into(), TypedValue::Text(["first drawer — é", "second drawer", "retired drawer"][index].into()));
                row.insert("parent_node_id".into(), TypedValue::Text("00000000-0000-4000-8000-000000000010".into()));
                row.insert("addedBy".into(), TypedValue::Text("v23-fixture".into()));
                row.insert("embeddingModelID".into(), TypedValue::Text("fixture-v1".into()));
                if index == 1 { row.insert("operationalBitmap".into(), TypedValue::Bitmap(134217728)); }
                if index == 2 { row.insert("tombstonedAt".into(), TypedValue::Timestamp(NOW)); }
            } else {
                row.insert("subject".into(), TypedValue::Text(["sky", "sun"][index].into()));
                row.insert("predicate".into(), TypedValue::Text("is".into()));
                row.insert("object".into(), TypedValue::Text(["blue", "bright"][index].into()));
                row.insert("sourceDrawerID".into(), TypedValue::Text("00000000-0000-4000-8000-000000000000".into()));
                row.insert("evidenceQuote".into(), TypedValue::Text(["blue sky", "bright sun"][index].into()));
                if index == 1 {
                    row.insert("adjectiveBitmap".into(), TypedValue::Bitmap(16));
                    row.insert("operationalBitmap".into(), TypedValue::Bitmap(16384));
                }
            }
            storage.row_store().insert(table_name, row).expect("seed historical row");
        }
    }
    storage.row_store().insert("manifest", BTreeMap::from([
        ("key".into(), TypedValue::Text("v24-fixture".into())),
        ("value".into(), TypedValue::Text("keep me — é".into())),
    ])).expect("seed manifest row");
}

pub(super) fn snapshot(storage: &dyn Storage) -> Rows {
    schema::schema().tables.iter().map(|table| {
        let order: Vec<_> = table.primary_key.iter()
            .map(|key| OrderClause::ascending(Column::new(&table.name, key))).collect();
        let rows = storage.row_store().query(&table.name, None, &order, None, None)
            .expect("snapshot every Locus table").into_iter().map(|row| row.values).collect();
        (table.name.clone(), rows)
    }).collect()
}

pub(super) fn require_populated(rows: &Rows) {
    assert_eq!(rows["drawers"].len(), 3);
    assert_eq!(rows["kg_facts"].len(), 2);
    assert_eq!(rows["manifest"], vec![BTreeMap::from([
        ("key".into(), TypedValue::Text("v24-fixture".into())),
        ("value".into(), TypedValue::Text("keep me — é".into())),
    ])]);
    assert_eq!(rows["drawers"].iter().map(|row| row.get("content")).collect::<Vec<_>>(),
        vec![Some(&TypedValue::Text("first drawer — é".into())),
             Some(&TypedValue::Text("second drawer".into())),
             Some(&TypedValue::Text("retired drawer".into()))]);
    assert_eq!(rows["kg_facts"].iter().map(|row| row.get("object")).collect::<Vec<_>>(),
        vec![Some(&TypedValue::Text("blue".into())), Some(&TypedValue::Text("bright".into()))]);
}

pub(super) fn sqlite_catalog(path: &str) -> BTreeSet<String> {
    let connection = sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap().unwrap();
    let mut statement = connection.prepare("SELECT name FROM sqlite_master WHERE type = 'index' ORDER BY name").unwrap();
    let names = statement.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect();
    names
}

pub(super) fn require_before(names: &BTreeSet<String>) {
    for name in OLD.into_iter().chain(KEPT) { assert!(names.contains(name), "missing pre-state index {name}"); }
}

pub(super) fn require_after(names: &BTreeSet<String>, before: Option<&BTreeSet<String>>) {
    for name in OLD { assert!(!names.contains(name), "legacy index survived: {name}"); }
    for name in KEPT { assert!(names.contains(name), "required index lost: {name}"); }
    if let Some(before) = before {
        let expected: BTreeSet<_> = before.iter().filter(|name| !OLD.contains(&name.as_str())).cloned().collect();
        assert_eq!(*names, expected, "only the three legacy indices may disappear");
    }
}
