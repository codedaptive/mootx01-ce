// attached_excluded_tables.rs: `attached_excluded_tables`, the tables no attached component declares.

use std::collections::BTreeSet;

/// Table names that `attached_component_declarations` must NEVER declare.
pub fn attached_excluded_tables() -> BTreeSet<&'static str> {
    [
        "chunks",
        "corpus_metadata",
        "corpus_documents",
        "corpus_passages",
        "corpus_index_configuration",
        "removed_sources",
        // The standalone erasure fact (S-211): attached estates erase through LocusKit.
        "corpus_erasures",
        "corpus_sync_engine_state",
        "corpus_content_changes",
    ]
    .into_iter()
    .collect()
}
