// passages_store.rs: `CorpusPassagesStore`, the standalone passage ranges (standalone-passages builds only).

use persistence_kit::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, TableDeclaration};

/// The kit that owns the standalone passage-range table. A standalone engine opens it only when
/// its index unit is token windows. It is not a component of the standalone profile, so turning
/// passages on leaves the profile version unchanged.
pub struct CorpusPassagesStore;

impl CorpusPassagesStore {
    /// The passage-range table and its content index. A passage row is a RANGE over canonical
    /// text; it holds no verbatim text.
    pub fn schema_declaration() -> SchemaDeclaration {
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
}
