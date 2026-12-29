//! Closed-enum predicate algebra.
//!
//! The `StoragePredicate` algebra. Three operator families:
//! logical, comparison, bitmap. Backends compile to native
//! query languages; the kit treats the predicate as opaque
//! except for compilation.

mod escape_like_literal;
mod like;
mod order_clause;
mod order_direction;
mod storage_predicate;

pub use escape_like_literal::escape_like_literal;
pub(crate) use like::{like_fold, like_matches, like_tokens, LikeToken};
pub use order_clause::OrderClause;
pub use order_direction::OrderDirection;
pub use storage_predicate::StoragePredicate;

#[cfg(test)]
mod like_tests {
    use super::*;

    #[test]
    fn escape_like_literal_escapes_both_wildcards_and_the_escape() {
        assert_eq!(escape_like_literal("50%_off\\", '\\'), "50\\%\\_off\\\\");
        assert_eq!(escape_like_literal("a!b", '!'), "a!!b");
        assert_eq!(escape_like_literal("plain", '!'), "plain");
    }

    #[test]
    fn like_matches_follows_the_sqlite_rule() {
        assert!(like_matches("abc", "a_c", None));
        assert!(!like_matches("ac", "a_c", None));
        assert!(like_matches("a\nc", "a_c", None));
        assert!(like_matches("aéc", "a_c", None));
        assert!(like_matches("a\nbc", "a%c", None));
        assert!(like_matches("ABC", "abc", None));
        assert!(!like_matches("éa", "Éa", None));
        assert!(like_matches("a%c", "a!%c", Some('!')));
        assert!(!like_matches("abc", "a!%c", Some('!')));
        assert!(!like_matches("abc!", "abc!", Some('!')));
        assert!(like_matches("ac", "a_c", Some('_')));
        assert!(like_matches("xaabaab", "%aab", None));
        assert!(like_matches("", "%", None));
        assert!(!like_matches("", "_", None));
        assert!(!like_matches("abcd", "abc", None));
    }
}
