use std::collections::BTreeMap;
use locus_kit::schema;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::types::{ColumnType, TypedValue};
use persistence_kit::Storage;

pub fn historical_schema(version: i32) -> SchemaDeclaration {
    let mut schema = schema::schema();
    schema.version = version;
    schema.migrations.clear();
    schema.indices.clear();
    for table in &mut schema.tables {
        if version == 10 && table.name == "kg_facts" {
            table.columns.retain(|column| !["addedBy", "foreignSourceKey", "foreignRecordID"].contains(&column.name.as_str()));
        }
        if table.name == "snapshot_registry" {
            table.columns.retain(|column| !["physical_time", "logical_count", "node_id"].contains(&column.name.as_str()));
        }
    }
    schema
}

pub fn insert_row(storage: &dyn Storage, schema: &SchemaDeclaration, table_name: &str, overrides: &[(&str, TypedValue)]) {
    let table = schema.tables.iter().find(|table| table.name == table_name).unwrap();
    let mut row = BTreeMap::new();
    for column in &table.columns {
        let value = if column.nullable { TypedValue::Null }
        else if let Some(value) = &column.default_value { value.clone() }
        else { match column.column_type {
            ColumnType::Text => TypedValue::Text(String::new()),
            ColumnType::Int => TypedValue::Int(0),
            ColumnType::Bitmap => TypedValue::Bitmap(0),
            ColumnType::Timestamp => TypedValue::Timestamp(1_700_000_000_000),
            _ => panic!("unexpected fixture column {}", column.name),
        }};
        row.insert(column.name.clone(), value);
    }
    for (name, value) in overrides { row.insert((*name).into(), value.clone()); }
    storage.row_store().insert(table_name, row).unwrap();
}

pub fn upgrade(storage: &dyn persistence_kit::Storage) {
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    locus_kit_schema_migrations::upgrade_locus_kit_schema(
        storage, Some(&admission), &|_: &str| uuid::Uuid::nil(), 25,
    ).expect("upgrade to current");
}
