// word_class_table/swap_global_table_from_precedence.rs — swap_global_table_from_precedence, the post-reduce swap.

use super::{load_with_precedence, swap_global_table, table_version};
use std::path::Path;

/// Re-resolve the table via writable-artifact precedence at `artifact_path` and
/// publish it as the new live snapshot. This is the canonical post-reduce swap:
/// the reducer has just written the merged writable artifact, so re-resolving
/// picks it up and the running tagger learns the merged tokens immediately.
/// Returns the new version, or `None` if the table failed to resolve (the live
/// table is then left unchanged — never replaced by an empty table).
pub fn swap_global_table_from_precedence(artifact_path: &Path) -> Option<u64> {
    let resolved = load_with_precedence(artifact_path)?;
    swap_global_table(resolved);
    Some(table_version())
}
