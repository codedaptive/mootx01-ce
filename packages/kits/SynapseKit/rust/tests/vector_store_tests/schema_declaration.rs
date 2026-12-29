// codechi:test rit
//! The schema declaration: its version, indexes, tables and migrations.

use super::*;

// Schema declaration and projection guard tests.

/// Schema version is v7.
///
/// Guards the version: if schema_version drifts below 6, the shadow-swap
/// generation columns and vector_generations registry will not be created for
/// new estates. The vectors UNIQUE constraint covers (item_id, vector_index, model_id, generation).
#[test]
fn schema_declaration_is_version_seven() {
    let schema = VectorStore::schema_declaration();
    assert_eq!(schema.version, 7, "SynapseKit schema must be v7 after the span-rows index was added");
}

/// v7: the span write's delete predicate has an index carrying all four of
/// its terms, declared for fresh estates and migrated onto existing ones by
/// v6→v7. Without it the planner walks every span row of the model per
/// item.
#[test]
fn schema_declaration_contains_span_rows_index_and_its_migration() {
    use persistence_kit::SchemaOperation;
    let schema = VectorStore::schema_declaration();
    let idx = schema
        .indices
        .iter()
        .find(|i| i.name == "idx_vectors_item_model_kind_generation")
        .expect("span-rows index declared");
    assert_eq!(idx.table, "vectors");
    assert_eq!(idx.columns, vec!["item_id", "model_id", "kind", "generation"]);
    assert!(!idx.unique);
    let m = schema
        .migrations
        .iter()
        .find(|m| m.from_version == 6 && m.to_version == 7)
        .expect("v6→v7 migration present");
    assert_eq!(m.operations.len(), 1);
    match &m.operations[0] {
        SchemaOperation::AddIndex(decl) => {
            assert_eq!(decl.name, "idx_vectors_item_model_kind_generation");
            assert_eq!(decl.columns, vec!["item_id", "model_id", "kind", "generation"]);
        }
        other => panic!("v6→v7 migration operation must be AddIndex, got {other:?}"),
    }
}

/// The schema declaration includes idx_vectors_filed_at_item (added at v4).
///
/// Guards that the index is present in the declared schema so fresh installs
/// get it immediately and existing estates receive it via the v3→v4 migration.
/// The index covers `recent_item_ids` ORDER BY filed_at DESC, item_id ASC —
/// without it every call performs a full-table scan + filesort on large estates.
#[test]
fn schema_declaration_contains_filed_at_item_index() {
    let schema = VectorStore::schema_declaration();
    let idx = schema.indices.iter().find(|i| i.name == "idx_vectors_filed_at_item");
    assert!(idx.is_some(), "idx_vectors_filed_at_item must be declared in schema");
    let idx = idx.unwrap();
    assert_eq!(idx.table, "vectors");
    assert_eq!(idx.columns, vec!["filed_at", "item_id"]);
    assert!(!idx.unique);
}

/// v3→v4 migration is declared and well-formed.
///
/// Guards the migration path for existing estates: a v3 estate must receive
/// exactly one migration that adds idx_vectors_filed_at_item. If this migration
/// is absent, existing production estates keep their full-scan behaviour after
/// upgrading.
#[test]
fn schema_declaration_has_v3_to_v4_index_migration() {
    use persistence_kit::SchemaOperation;
    let schema = VectorStore::schema_declaration();
    let m = schema.migrations.iter().find(|m| m.from_version == 3 && m.to_version == 4);
    assert!(m.is_some(), "v3→v4 migration must be present");
    let m = m.unwrap();
    assert_eq!(m.operations.len(), 1, "v3→v4 migration must contain exactly one operation");
    match &m.operations[0] {
        SchemaOperation::AddIndex(decl) => {
            assert_eq!(decl.name, "idx_vectors_filed_at_item");
            assert_eq!(decl.columns, vec!["filed_at", "item_id"]);
        }
        other => panic!("v3→v4 migration operation must be AddIndex, got {other:?}"),
    }
}

/// The schema declaration includes the `hnsw_graph` table (added at v5).
///
/// Guards that the table is present with the correct columns and primary key so
/// fresh installs get it directly and existing v4 estates receive it via the
/// v4→v5 migration; the GLK composite schema fixture depends on the column order and PK.
#[test]
fn schema_declaration_contains_hnsw_graph_table() {
    let schema = VectorStore::schema_declaration();
    let tbl = schema.tables.iter().find(|t| t.name == "hnsw_graph");
    assert!(tbl.is_some(), "hnsw_graph table must be declared in v5 schema");
    let tbl = tbl.unwrap();

    // Column names in declaration order.
    // hnsw_graph rows carry a `generation` tag that load_hnsw_graph_if_present filters on.
    let col_names: Vec<&str> = tbl.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(col_names, vec!["model_id", "node_idx", "node_id", "layer", "neighbours", "generation"],
        "hnsw_graph columns must match Swift declaration order (v6 adds generation)");

    // Primary key.
    assert_eq!(tbl.primary_key, vec!["model_id", "node_idx", "layer"],
        "hnsw_graph PK must be (model_id, node_idx, layer)");

    // Not append-only; not hashable (device-local derived state, not audited).
    assert!(!tbl.append_only, "hnsw_graph must not be append_only");
    assert!(!tbl.hashable, "hnsw_graph must not be hashable");
}

/// v4→v5 migration is declared and creates the hnsw_graph table.
///
/// Guards the migration path for existing v4 estates: they must receive a
/// CreateTable(hnsw_graph) migration so the HNSW graph storage is available
/// after upgrade. Without this migration, v4 estates opened post-upgrade would
/// fail any write to hnsw_graph on their first HNSW rebuild.
#[test]
fn schema_declaration_has_v4_to_v5_hnsw_graph_migration() {
    use persistence_kit::SchemaOperation;
    let schema = VectorStore::schema_declaration();
    let m = schema.migrations.iter().find(|m| m.from_version == 4 && m.to_version == 5);
    assert!(m.is_some(), "v4→v5 migration must be present");
    let m = m.unwrap();
    assert_eq!(m.operations.len(), 1, "v4→v5 migration must contain exactly one operation");
    match &m.operations[0] {
        SchemaOperation::CreateTable(decl) => {
            assert_eq!(decl.name, "hnsw_graph",
                "v4→v5 migration must create the hnsw_graph table");
            let col_names: Vec<&str> = decl.columns.iter().map(|c| c.name.as_str()).collect();
            assert_eq!(col_names, vec!["model_id", "node_idx", "node_id", "layer", "neighbours"],
                "hnsw_graph migration columns must match schema declaration");
            assert_eq!(decl.primary_key, vec!["model_id", "node_idx", "layer"],
                "hnsw_graph migration PK must match schema declaration");
        }
        other => panic!("v4→v5 migration operation must be CreateTable, got {other:?}"),
    }
}
