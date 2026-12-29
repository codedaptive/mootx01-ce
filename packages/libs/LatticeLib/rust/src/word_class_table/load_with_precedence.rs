// word_class_table/load_with_precedence.rs — load_with_precedence, the writable artifact first, then the bundled bytes.

use super::{load_writable_table, WordClassTableCache, BUNDLED_TABLE_JSON};
use std::collections::HashSet;
use std::path::Path;

/// Returns a `WordClassTableCache` populated from the best available source,
/// implementing writable-artifact load precedence (cookbook §1.3/§2.2):
///   1. Writable merged artifact at `artifact_path`, if present and valid.
///   2. Compile-time bundled bytes, as fallback.
///
/// Used to seed the live process-global holder at startup (`seed_global_table`)
/// and to re-resolve it for the post-reduce live swap
/// (`swap_global_table_from_precedence`). A table the reducer writes during this
/// process's lifetime is adopted IN-SESSION via the live swap (cookbook
/// §1.3/§2.2) and is also picked up by the startup seed on any future process
/// start; both paths resolve the same writable-first precedence. This function
/// does not reconcile versions: startup seeds reconcile in `seed_global_table`,
/// and post-reduce swaps use the artifact the reducer has already reconciled.
pub fn load_with_precedence(artifact_path: &Path) -> Option<WordClassTableCache> {
    // Priority 1: writable merged artifact (contains learned tokens).
    if let Some(merged) = load_writable_table(artifact_path) {
        let noun_set: HashSet<String> = merged.nouns.into_iter().collect();
        let verb_set: HashSet<String> = merged.verbs.into_iter().collect();
        return Some(WordClassTableCache { noun_set, verb_set });
    }
    // Priority 2: compile-time bundled bytes (pristine table).
    WordClassTableCache::from_json(BUNDLED_TABLE_JSON)
}
