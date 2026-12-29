// index_state.rs: `index_state`, the index-state component at the split, and its partial index.

use persistence_kit::{
    Column, ColumnDeclaration, IndexDeclaration, SchemaDeclaration, StoragePredicate, TableDeclaration,
    TypedValue,
};

/// The partial index over the tombstones whose vector rows a shared family kept, as it is at the
/// split. The legacy profile ladders add it in their shared-rows hops.
pub fn split_shared_rows_retained_index() -> IndexDeclaration {
    IndexDeclaration::new(
        "idx_corpus_index_state_shared_rows_retained",
        "corpus_index_state",
        vec!["content_id".to_string()],
    )
    .with_predicate(StoragePredicate::BitmaskAll {
        column: Column::new("corpus_index_state", "operational_bitmap"),
        // Bit 0 (removed) | bit 16 (shared rows retained). The value is frozen at the split, so
        // it is a literal and not the live bit constants.
        mask: 65537,
    })
}

/// The index-state component at the split.
pub(super) fn index_state() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKitIndexState",
        5,
        vec![
            TableDeclaration::new(
                "corpus_index_state",
                vec![
                    ColumnDeclaration::text("content_id"),
                    ColumnDeclaration::int("revision"),
                    ColumnDeclaration::text("digest"),
                    ColumnDeclaration::int("index_version"),
                    ColumnDeclaration::text("applied_cursor").nullable(),
                    ColumnDeclaration::timestamp("updated_at"),
                    ColumnDeclaration::bitmap("operational_bitmap"),
                ],
                vec!["content_id".to_string()],
            ),
            TableDeclaration::new(
                "corpus_bitmap_generation",
                vec![
                    ColumnDeclaration::int("singleton_id"),
                    ColumnDeclaration::int("basis_generation").with_default(TypedValue::Int(0)),
                ],
                vec!["singleton_id".to_string()],
            ),
        ],
    )
    .with_indices(vec![split_shared_rows_retained_index()])
}
