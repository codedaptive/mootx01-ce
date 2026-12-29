// basis.rs: `basis`, the provider-basis component at the split, and its metadata table.

use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration, TypedValue};

/// The table with one row of training metadata per (model_id, model_version), as it is at the
/// split. The legacy profile ladders create it in their last hop.
pub fn split_basis_meta_table() -> TableDeclaration {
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

/// The provider-basis component at the split.
pub(super) fn basis() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKitBasis",
        5,
        vec![
            TableDeclaration::new(
                "corpus_provider_basis",
                vec![
                    ColumnDeclaration::text("model_id"),
                    ColumnDeclaration::text("model_version"),
                    ColumnDeclaration::int("part_index").with_default(TypedValue::Int(0)),
                    ColumnDeclaration::blob("basis"),
                    ColumnDeclaration::timestamp("trained_at"),
                    ColumnDeclaration::int("trained_chunk_count"),
                    ColumnDeclaration::json("ext").nullable(),
                ],
                vec!["model_id".to_string(), "model_version".to_string(), "part_index".to_string()],
            ),
            split_basis_meta_table(),
        ],
    )
}
