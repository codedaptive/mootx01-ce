//! The shared LIKE matcher: pattern tokens, the ASCII case fold, and the match walk.

/// One element of a LIKE pattern once its escapes are applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LikeToken {
    /// `%`: any run of zero or more characters.
    AnyRun,
    /// `_`: exactly one character.
    AnyOne,
    /// A character that must be present, compared by `like_fold`.
    Literal(char),
}

/// SQLite's LIKE case rule: ASCII `A`-`Z` fold to `a`-`z`; every other
/// character, non-ASCII letters included, compares exactly.
pub(crate) fn like_fold(c: char) -> char {
    c.to_ascii_lowercase()
}

/// Read `pattern` into tokens under the `StoragePredicate::LikePattern` rule, the
/// escape checked before the wildcards. `None` when the pattern ends in a lone
/// escape, which matches no row (SQLite's answer for it).
pub(crate) fn like_tokens(pattern: &str, escape: Option<char>) -> Option<Vec<LikeToken>> {
    let mut tokens = Vec::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if Some(c) == escape {
            tokens.push(LikeToken::Literal(chars.next()?));
        } else if c == '%' {
            tokens.push(LikeToken::AnyRun);
        } else if c == '_' {
            tokens.push(LikeToken::AnyOne);
        } else {
            tokens.push(LikeToken::Literal(c));
        }
    }
    Some(tokens)
}

/// Whether `text` matches `pattern` under the `StoragePredicate::LikePattern` rule.
/// The in-memory row store and dataset store both evaluate LIKE here, so they
/// agree with each other and with SQLite.
pub(crate) fn like_matches(text: &str, pattern: &str, escape: Option<char>) -> bool {
    let Some(tokens) = like_tokens(pattern, escape) else { return false };
    let text: Vec<char> = text.chars().collect();
    // Greedy match with one backtrack point: on a mismatch, retry from the
    // latest `%` with it covering one more character. A later `%` replaces the
    // point, so the walk is O(text * pattern) at worst, with no recursion.
    let (mut t, mut p) = (0usize, 0usize);
    // (token index after the latest `%`, text index that `%` resumes from)
    let mut resume: Option<(usize, usize)> = None;
    while t < text.len() {
        let step = match tokens.get(p) {
            Some(LikeToken::AnyRun) => {
                resume = Some((p + 1, t));
                p += 1;
                continue;
            }
            Some(LikeToken::AnyOne) => true,
            Some(LikeToken::Literal(c)) => like_fold(*c) == like_fold(text[t]),
            None => false,
        };
        if step {
            t += 1;
            p += 1;
        } else if let Some((after, at)) = resume {
            p = after;
            t = at + 1;
            resume = Some((after, at + 1));
        } else {
            return false;
        }
    }
    tokens[p..].iter().all(|token| *token == LikeToken::AnyRun)
}
