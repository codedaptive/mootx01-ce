// token_compaction/migrate.rs
//
// `migrate`: Migrate a dropped token's trailing clause punctuation onto the previous emitted token —
// unless it already ends with clause punctuation (no doubling) or there is no previous token.

use super::is_clause_punct::is_clause_punct;

/// Migrate a dropped token's trailing clause punctuation onto the
/// previous emitted token — unless it already ends with clause
/// punctuation (no doubling) or there is no previous token.
pub(super) fn migrate(punctuation: &str, out: &mut [String]) {
    if punctuation.is_empty() {
        return;
    }
    let Some(last) = out.last_mut() else { return };
    let Some(last_char) = last.chars().last() else { return };
    if is_clause_punct(last_char) {
        return;
    }
    last.push_str(punctuation);
}
