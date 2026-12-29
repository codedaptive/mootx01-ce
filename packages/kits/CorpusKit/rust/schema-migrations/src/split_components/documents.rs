// documents.rs: `documents`, the canonical-documents component at the split.

use persistence_kit::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, TableDeclaration};

/// The canonical-documents component at the split.
pub(super) fn documents() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKitDocuments",
        2,
        vec![
            TableDeclaration::new(
                "corpus_documents",
                vec![
                    ColumnDeclaration::text("content_id"),
                    ColumnDeclaration::int("revision"),
                    ColumnDeclaration::text("digest"),
                    ColumnDeclaration::text("text"),
                    ColumnDeclaration::text("dense_text").nullable(),
                    ColumnDeclaration::timestamp("created_at"),
                    ColumnDeclaration::timestamp("updated_at"),
                ],
                vec!["content_id".to_string()],
            ),
            TableDeclaration::new(
                "corpus_content_changes",
                vec![
                    ColumnDeclaration::int("seq"),
                    ColumnDeclaration::text("content_id"),
                    ColumnDeclaration::int("revision"),
                    ColumnDeclaration::text("digest").nullable(),
                    ColumnDeclaration::int("kind"),
                    ColumnDeclaration::timestamp("changed_at"),
                ],
                vec!["seq".to_string()],
            ),
        ],
    )
    .with_indices(vec![IndexDeclaration::new(
        "idx_corpus_content_changes_content",
        "corpus_content_changes",
        vec!["content_id".to_string()],
    )])
}
