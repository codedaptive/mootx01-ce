// word_class_table/table_version.rs — table_version, the current live-swap version.

use super::TABLE_VERSION;
use std::sync::atomic::Ordering;

/// The current live-swap version (0 = seed).
pub fn table_version() -> u64 {
    TABLE_VERSION.load(Ordering::SeqCst)
}
