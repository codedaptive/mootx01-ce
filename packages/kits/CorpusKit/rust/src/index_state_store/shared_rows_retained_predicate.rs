// shared_rows_retained_predicate.rs: `shared_rows_retained_predicate`, the release sweep's and its partial index's one predicate.

use crate::index_state_operational::{INDEX_BIT_REMOVED, INDEX_BIT_SHARED_ROWS_RETAINED};
use persistence_kit::{Column, StoragePredicate};

/// The predicate of the release sweep and of its partial index: a tombstone
/// (`removed`, bit 0) whose vector rows a shared family kept (bit 16), so its
/// delete is still owed. `shared_rows_retained_content_ids` queries with it and
/// `schema_declaration` declares it as the index's `WHERE`. Both build it here,
/// so they cannot drift apart: a partial index serves a query only when the
/// query's WHERE carries the index's terms, and a copied mask that drifted
/// would leave the sweep scanning the whole checkpoint table.
pub(crate) fn shared_rows_retained_predicate() -> StoragePredicate {
    StoragePredicate::BitmaskAll {
        column: Column::new("corpus_index_state", "operational_bitmap"),
        mask: INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED,
    }
}
