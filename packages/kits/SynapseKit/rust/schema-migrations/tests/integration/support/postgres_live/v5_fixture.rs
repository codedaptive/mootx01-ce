//! VectorStore's schema v5 declaration on PostgreSQL and a v5 `vectors` row.

use super::*;

// ---------------------------------------------------------------------------
// Fixture
// ---------------------------------------------------------------------------

/// VectorStore as schema v5 declared it on PostgreSQL: `vectors` without
/// `generation` and UNIQUE(item_id, vector_index, model_id), `hnsw_graph`
/// without `generation`, no `vector_generations`, and the v3 -> v5 ladder.
pub(crate) fn v5_declaration() -> SchemaDeclaration {
    let current = VectorStore::schema_declaration();
    let vectors = TableDeclaration::new(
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
        ],
        vec!["id".to_string()],
    )
    .with_unique_constraints(vec![vec![
        "item_id".to_string(),
        "vector_index".to_string(),
        "model_id".to_string(),
    ]]);
    let hnsw_graph = TableDeclaration::new(
        "hnsw_graph",
        vec![
            ColumnDeclaration::text("model_id"),
            ColumnDeclaration::int("node_idx"),
            ColumnDeclaration::text("node_id"),
            ColumnDeclaration::int("layer"),
            ColumnDeclaration::blob("neighbours"),
        ],
        vec!["model_id".to_string(), "node_idx".to_string(), "layer".to_string()],
    );
    let index = |name: &str, columns: &[&str]| {
        IndexDeclaration::new(name, "vectors", columns.iter().map(|c| c.to_string()).collect())
    };
    SchemaDeclaration::new(current.kit_id.clone(), 5, vec![vectors, hnsw_graph])
        .with_indices(vec![
            index("idx_vectors_item", &["item_id"]),
            index("idx_vectors_model_item", &["model_id", "item_id"]),
            index("idx_vectors_filed_at_item", &["filed_at", "item_id"]),
        ])
        .with_migrations(
            current
                .migrations
                .into_iter()
                .filter(|m| m.to_version <= 5)
                .collect(),
        )
}

/// A vectors row in the v5 layout (no `generation`).
pub(crate) fn v5_row(id: Uuid, item_id: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("item_id".to_string(), TypedValue::Text(item_id.to_string())),
        ("vector_index".to_string(), TypedValue::Int(0)),
        ("model_id".to_string(), TypedValue::Text("pg-migration-model".to_string())),
        ("model_version".to_string(), TypedValue::Text("1".to_string())),
        ("kind".to_string(), TypedValue::Int(0)),
        ("dim".to_string(), TypedValue::Int(256)),
        ("payload".to_string(), TypedValue::Blob(vec![0xA5; 32])),
        ("scale".to_string(), TypedValue::Null),
        ("filed_at".to_string(), TypedValue::Timestamp(1_700_000_000)),
        ("ext".to_string(), TypedValue::Null),
    ])
}
