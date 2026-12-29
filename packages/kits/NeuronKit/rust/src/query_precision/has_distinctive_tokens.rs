// query_precision/has_distinctive_tokens.rs
//
// The `has_distinctive_tokens` function.

use super::distinctive_tokens;

/// Whether `query` contains at least one distinctive token (a number or a word
/// with an uppercase letter). When true, the exact-token gate in
/// `moot_recall_precise` applies: a result set where no candidate contains any
/// of those tokens should be suppressed (not_found) rather than returned as a
/// confident ranked list.
pub fn has_distinctive_tokens(query: &str) -> bool {
    !distinctive_tokens(query).is_empty()
}
