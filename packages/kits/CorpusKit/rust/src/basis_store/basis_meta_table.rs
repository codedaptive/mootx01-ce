use persistence_kit::{ColumnDeclaration, TableDeclaration};

/// The table with one row of training metadata per (model_id, model_version).
pub fn basis_meta_table() -> TableDeclaration {
    TableDeclaration::new(
        "corpus_provider_basis_meta",
        vec![
            ColumnDeclaration::text("model_id"),
            ColumnDeclaration::text("model_version"),
            ColumnDeclaration::timestamp("trained_at"),
            ColumnDeclaration::int("trained_chunk_count"),
        ],
        vec!["model_id".to_string(), "model_version".to_string()],
    )
}
