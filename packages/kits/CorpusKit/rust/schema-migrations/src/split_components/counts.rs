// counts.rs: `counts`, the provider-counts component at the split.

use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

/// The provider-counts component at the split.
pub(super) fn counts() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKitCounts",
        4,
        vec![
            TableDeclaration::new(
                "corpus_provider_counts",
                vec![
                    ColumnDeclaration::text("model_id"),
                    ColumnDeclaration::text("model_version"),
                    ColumnDeclaration::blob("counts"),
                    ColumnDeclaration::int("doc_count"),
                    ColumnDeclaration::int("vocab_size"),
                    ColumnDeclaration::timestamp("updated_at"),
                    ColumnDeclaration::json("ext").nullable(),
                ],
                vec!["model_id".to_string(), "model_version".to_string()],
            ),
            TableDeclaration::new(
                "corpus_provider_count_references",
                vec![
                    ColumnDeclaration::text("model_id"),
                    ColumnDeclaration::text("model_version"),
                    ColumnDeclaration::text("content_id"),
                    ColumnDeclaration::int("revision"),
                    ColumnDeclaration::text("digest"),
                    ColumnDeclaration::timestamp("updated_at"),
                    ColumnDeclaration::json("ext").nullable(),
                ],
                vec!["model_id".to_string(), "model_version".to_string(), "content_id".to_string()],
            ),
            TableDeclaration::new(
                "corpus_provider_vocab",
                vec![
                    ColumnDeclaration::text("model_id"),
                    ColumnDeclaration::text("model_version"),
                    ColumnDeclaration::text("term"),
                    ColumnDeclaration::blob("vector"),
                    ColumnDeclaration::json("ext").nullable(),
                ],
                vec!["model_id".to_string(), "model_version".to_string(), "term".to_string()],
            ),
            TableDeclaration::new(
                "corpus_provider_term_dictionary",
                vec![
                    ColumnDeclaration::int("term_id"),
                    ColumnDeclaration::text("term"),
                    // Bitmask of the models that know the term.
                    ColumnDeclaration::int("models"),
                ],
                vec!["term_id".to_string()],
            ),
            TableDeclaration::new(
                "corpus_provider_term_payload",
                vec![
                    ColumnDeclaration::int("model_id"),
                    ColumnDeclaration::int("term_id"),
                    ColumnDeclaration::blob("vector"),
                ],
                vec!["model_id".to_string(), "term_id".to_string()],
            ),
        ],
    )
}
