// word_class_table/word_class_table_cache.rs — WordClassTableCache, one immutable snapshot of the table's sets.

use std::collections::HashSet;

/// One immutable snapshot of the parsed table's derived membership sets. A
/// snapshot is never mutated in place; the live swap publishes a NEW snapshot
/// into `GLOBAL_TABLE` (in `word_class_table.rs`), so a reader holding an `Arc` to a snapshot
/// cannot observe a torn read. `Clone` produces an independent snapshot (used by
/// the live-swap force-tests to publish a derived table).
#[derive(Clone)]
pub struct WordClassTableCache {
    pub noun_set: HashSet<String>,
    pub verb_set: HashSet<String>,
}
