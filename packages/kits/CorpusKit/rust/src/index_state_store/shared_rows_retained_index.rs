// shared_rows_retained_index.rs: `shared_rows_retained_index`, the release sweep's partial index.

use super::shared_rows_retained_predicate;
use persistence_kit::IndexDeclaration;

/// The partial index over the tombstones whose vector rows a shared family kept, which the
/// release sweep reads.
pub fn shared_rows_retained_index() -> IndexDeclaration {
    IndexDeclaration::new(
        "idx_corpus_index_state_shared_rows_retained",
        "corpus_index_state",
        vec!["content_id".to_string()],
    )
    .with_predicate(shared_rows_retained_predicate())
}
