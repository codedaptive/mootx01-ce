// codechi:test rit
//! Pins the PostgreSQL statements of the VectorStore v5 → v6 hop.
//! The Swift port asserts the same statements.

use persistence_kit::SchemaOperation;
use synapsekit::VectorStore;

/// The hop's PostgreSQL statements, in order. The Swift port pins the same text.
const EXPECTED_POSTGRESQL_STATEMENTS: [&str; 4] = [
    "ALTER TABLE \"vectors\" ADD COLUMN IF NOT EXISTS \"generation\" BIGINT NOT NULL DEFAULT 0",
    "ALTER TABLE \"vectors\" DROP CONSTRAINT IF EXISTS \"vectors_item_id_vector_index_model_id_key\"",
    "ALTER TABLE \"vectors\" DROP CONSTRAINT IF EXISTS \"vectors_item_id_vector_index_model_id_generation_key\"",
    "ALTER TABLE \"vectors\" ADD CONSTRAINT \"vectors_item_id_vector_index_model_id_generation_key\" UNIQUE (\"item_id\", \"vector_index\", \"model_id\", \"generation\")",
];

#[test]
fn v5_to_v6_hop_carries_the_postgresql_statements() {
    let schema = VectorStore::schema_declaration();
    let hop = schema
        .migrations
        .iter()
        .find(|m| m.from_version == 5 && m.to_version == 6)
        .expect("the 5 -> 6 hop is declared");
    let statements: Vec<&str> = hop
        .operations
        .iter()
        .filter_map(|op| match op {
            SchemaOperation::Custom { postgresql, .. } => postgresql.as_deref(),
            _ => None,
        })
        .collect();
    assert_eq!(statements, EXPECTED_POSTGRESQL_STATEMENTS);
}

