// inverted_index.rs: `inverted_index`, the inverted-index component at the split.

use persistence_kit::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, TableDeclaration};

/// The inverted-index component at the split.
pub(super) fn inverted_index() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "InvertedIndexStore",
        1,
        vec![
            TableDeclaration::new(
                "iix_termfreqs",
                vec![
                    ColumnDeclaration::text("term"),
                    ColumnDeclaration::text("item_id"),
                    ColumnDeclaration::int("freq"),
                ],
                vec!["term".to_string(), "item_id".to_string()],
            ),
            TableDeclaration::new(
                "iix_doclens",
                vec![ColumnDeclaration::text("item_id"), ColumnDeclaration::int("length")],
                vec!["item_id".to_string()],
            ),
        ],
    )
    .with_indices(vec![IndexDeclaration::new(
        "idx_iix_tf_item",
        "iix_termfreqs",
        vec!["item_id".to_string()],
    )])
}
