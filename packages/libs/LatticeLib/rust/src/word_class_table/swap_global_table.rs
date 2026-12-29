// word_class_table/swap_global_table.rs — swap_global_table, the in-session publish of a new snapshot.

use super::{global_cell, WordClassTableCache, TABLE_VERSION};
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// Atomically publish a new table snapshot IN-SESSION and bump the version.
/// The running tagger adopts the new membership sets on its next `word_class`
/// call.
pub fn swap_global_table(new_cache: WordClassTableCache) {
    let mut guard = global_cell().write().expect("GLOBAL_TABLE write lock poisoned");
    *guard = Arc::new(new_cache);
    TABLE_VERSION.fetch_add(1, Ordering::SeqCst);
}
