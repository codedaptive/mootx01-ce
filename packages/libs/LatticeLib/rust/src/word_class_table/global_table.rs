// word_class_table/global_table.rs — global_table, the current live table snapshot.

use super::{global_cell, WordClassTableCache};
use std::sync::Arc;

/// Returns an `Arc` clone of the current live table snapshot. Read-lock held
/// only for the clone; membership tests run on the returned `Arc` outside the
/// lock (no torn read).
pub fn global_table() -> Arc<WordClassTableCache> {
    Arc::clone(&global_cell().read().expect("GLOBAL_TABLE read lock poisoned"))
}
