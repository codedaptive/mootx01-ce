// passages.rs: `split_passages_component`, the optional passage-ranges kit at the split (standalone-passages builds only).

use persistence_kit::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, TableDeclaration};

/// The passage-ranges kit at the split. It is not a component of the standalone profile: a
/// store has it only when its index unit is token windows.
pub fn split_passages_component() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKitPassages",
        1,
        vec![TableDeclaration::new(
            "corpus_passages",
            vec![
                ColumnDeclaration::text("passage_id"),
                ColumnDeclaration::text("content_id"),
                ColumnDeclaration::int("revision"),
                ColumnDeclaration::text("digest"),
                ColumnDeclaration::int("utf8_start"),
                ColumnDeclaration::int("utf8_length"),
                ColumnDeclaration::text("policy_fingerprint"),
            ],
            vec!["passage_id".to_string()],
        )],
    )
    .with_indices(vec![IndexDeclaration::new(
        "idx_corpus_passages_content",
        "corpus_passages",
        vec!["content_id".to_string()],
    )])
}
