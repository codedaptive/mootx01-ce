//! `postgres_like_pattern`: a LIKE pattern rewritten for the ASCII-folded column.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// Predicate compilation — PostgreSQL $N placeholders.
// ─────────────────────────────────────────────────────────────────────

/// The ASCII capitals and their lower-case forms, for the translate() that
/// folds a LIKE column to SQLite's case rule. translate() maps character by
/// character, so only these 26 change and every non-ASCII letter compares
/// exactly, as SQLite's LIKE does (PostgreSQL's lower() and ILIKE would fold
/// by locale).
pub(super) const POSTGRES_LIKE_UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
pub(super) const POSTGRES_LIKE_LOWER: &str = "abcdefghijklmnopqrstuvwxyz";

/// `pattern` under the `StoragePredicate::LikePattern` rule, rewritten for
/// `translate(column, ...) LIKE $n ESCAPE '\'`: every literal ASCII-folded
/// (the column is folded the same way), a literal `%`, `_` or `\` written
/// behind a backslash, the wildcards bare. `None` when the pattern ends in a
/// lone escape, which matches no row. `ESCAPE '\'` is one backslash under
/// standard_conforming_strings, PostgreSQL's default since 9.1.
pub(super) fn postgres_like_pattern(pattern: &str, escape: Option<char>) -> Option<String> {
    let mut out = String::with_capacity(pattern.len());
    for token in like_tokens(pattern, escape)? {
        match token {
            LikeToken::AnyRun => out.push('%'),
            LikeToken::AnyOne => out.push('_'),
            LikeToken::Literal(c) => {
                let folded = like_fold(c);
                if matches!(folded, '%' | '_' | '\\') {
                    out.push('\\');
                }
                out.push(folded);
            }
        }
    }
    Some(out)
}
