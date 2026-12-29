// codechi:test rit
// schema_shape_tests.rs: the ingest-accounting schema declaration's shape.

use crate::engine::ingest_accounting_schema::schema_declaration;
use persistence_kit::ColumnType;
use std::collections::BTreeMap;
use super::test_constants::{CHECKPOINTS, MODEL_WORK, WORK};

#[test]
fn schema_shape() {
    let declaration = schema_declaration();
    assert_eq!(declaration.version, 1, "v1 local declaration");
    assert!(!declaration.kit_id.is_empty(), "declaration names its kit");
    assert!(declaration.migrations.is_empty(), "no migration ladder");
    assert!(declaration.indices.is_empty(), "no indices beyond primary keys");

    let mut names: Vec<&str> = declaration.tables.iter().map(|t| t.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, vec![CHECKPOINTS, MODEL_WORK, WORK], "exactly three tables");

    for table in &declaration.tables {
        assert!(table.unique_constraints.is_empty(), "{}: no unique constraints", table.name);
        assert!(table.generated_columns.is_empty(), "{}: no generated columns", table.name);
        let (primary_key, columns) = expected_shape(&table.name);
        let actual_key: Vec<&str> = table.primary_key.iter().map(String::as_str).collect();
        assert_eq!(actual_key, primary_key, "{}: primary key", table.name);
        let actual: BTreeMap<&str, (ColumnType, bool)> = table
            .columns
            .iter()
            .map(|c| (c.name.as_str(), (c.column_type, c.nullable)))
            .collect();
        assert_eq!(actual, columns, "{}: columns, types and nullability", table.name);
    }
}

fn expected_shape(
    table: &str,
) -> (Vec<&'static str>, BTreeMap<&'static str, (ColumnType, bool)>) {
    match table {
        WORK => (
            vec!["chunk_id"],
            BTreeMap::from([
                ("chunk_id", (ColumnType::Text, false)),
                ("source_id", (ColumnType::Text, false)),
                ("stamp", (ColumnType::Blob, false)),
                ("original_write_instant", (ColumnType::Timestamp, false)),
                ("admission_epoch", (ColumnType::Int, false)),
                ("admission_sequence", (ColumnType::Int, false)),
                ("requirements_bitmap", (ColumnType::Int, false)),
                ("keyword_epoch", (ColumnType::Int, false)),
                ("keyword_admission_sequence", (ColumnType::Int, false)),
                ("lifecycle_bitmap", (ColumnType::Int, false)),
            ]),
        ),
        MODEL_WORK => (
            vec!["chunk_id", "model_id", "model_version", "accounting_epoch"],
            BTreeMap::from([
                ("chunk_id", (ColumnType::Text, false)),
                ("model_id", (ColumnType::Text, false)),
                ("model_version", (ColumnType::Text, false)),
                ("accounting_epoch", (ColumnType::Int, false)),
                ("admission_sequence", (ColumnType::Int, false)),
                ("requirements_bitmap", (ColumnType::Int, false)),
                ("representation_bitmap", (ColumnType::Int, false)),
                ("basis_generation", (ColumnType::Int, false)),
                ("basis_digest", (ColumnType::Text, true)),
                ("codec_identity", (ColumnType::Blob, true)),
                ("derived_bitmap", (ColumnType::Int, false)),
                ("derived_admission_sequence", (ColumnType::Int, false)),
                ("payment_bitmap", (ColumnType::Int, false)),
                ("paid_admission_sequence", (ColumnType::Int, false)),
                ("payment_revision", (ColumnType::Int, false)),
            ]),
        ),
        CHECKPOINTS => (
            vec!["scope_kind", "resource_id"],
            BTreeMap::from([
                ("scope_kind", (ColumnType::Text, false)),
                ("resource_id", (ColumnType::Text, false)),
                ("bootstrap_version", (ColumnType::Int, false)),
                ("accounting_epoch", (ColumnType::Int, false)),
                ("revision", (ColumnType::Int, false)),
                ("last_admission_sequence", (ColumnType::Int, false)),
                ("maintenance_state", (ColumnType::Text, false)),
                ("model_versions", (ColumnType::Blob, false)),
                ("snapshot", (ColumnType::Blob, false)),
                ("updated_at", (ColumnType::Timestamp, false)),
            ]),
        ),
        other => panic!("unexpected table {other}"),
    }
}
