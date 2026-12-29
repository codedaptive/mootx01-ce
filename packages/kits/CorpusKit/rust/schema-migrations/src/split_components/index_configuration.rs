// index_configuration.rs: `index_configuration`, the index-configuration component at the split (standalone-passages builds only).

use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

/// The index-configuration component at the split.
pub(super) fn index_configuration() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKitIndexConfiguration",
        1,
        vec![TableDeclaration::new(
            "corpus_index_configuration",
            vec![
                ColumnDeclaration::int("singleton_id"),
                ColumnDeclaration::int("policy_version"),
                ColumnDeclaration::text("policy_fingerprint"),
                ColumnDeclaration::text("tokenizer_id"),
                ColumnDeclaration::int("window_tokens").nullable(),
                ColumnDeclaration::int("overlap_tokens").nullable(),
            ],
            vec!["singleton_id".to_string()],
        )],
    )
}
