//! `StoragePredicate`: the closed predicate enum and its AND/OR combinators.

use crate::types::{Column, TypedValue};

#[derive(Debug, Clone)]
pub enum StoragePredicate {
    // Logical
    And(Vec<StoragePredicate>),
    Or(Vec<StoragePredicate>),
    Not(Box<StoragePredicate>),
    IsTrue,
    IsFalse,

    // Comparison
    Eq(Column, TypedValue),
    Neq(Column, TypedValue),
    Lt(Column, TypedValue),
    Lte(Column, TypedValue),
    Gt(Column, TypedValue),
    Gte(Column, TypedValue),
    IsNull(Column),
    IsNotNull(Column),
    IsText(Column),
    In(Column, Vec<TypedValue>),
    /// `column LIKE pattern`, with an optional escape character. Every
    /// backend applies one rule, SQLite's built-in LIKE: `%` matches any run
    /// of characters and `_` exactly one (newlines included), ASCII letters
    /// compare case-insensitively and every other character exactly (no
    /// Unicode case folding), and the match covers the whole value. With
    /// `Some(escape)`, the escape makes the character after it literal; it is
    /// checked before the wildcards, so an escape of `%` or `_` stops that
    /// character being a wildcard, and a pattern ending in a lone escape
    /// matches no row. A NULL never matches. The rule is
    /// for text columns: on another column type the backends differ (SQLite
    /// matches the value's text form, InMemory never matches, PostgreSQL
    /// refuses the statement). Use
    /// [`escape_like_literal`](super::escape_like_literal) to match a literal string.
    LikePattern(Column, String, Option<char>),

    // Bitmap (Int64 / Bitmap columns only)
    BitmaskAll {
        column: Column,
        mask: i64,
    },
    BitmaskAny {
        column: Column,
        mask: i64,
    },
    BitmaskNone {
        column: Column,
        mask: i64,
    },
    BitwiseEq {
        column: Column,
        expected: i64,
        mask: i64,
    },

    // Rendering
    Literal(Box<StoragePredicate>),
}

impl StoragePredicate {
    /// Combine predicates with AND, short-circuiting trivial
    /// cases.
    pub fn all(predicates: Vec<StoragePredicate>) -> StoragePredicate {
        let mut filtered: Vec<StoragePredicate> = predicates
            .into_iter()
            .filter(|p| !matches!(p, StoragePredicate::IsTrue))
            .collect();
        if filtered.is_empty() {
            return StoragePredicate::IsTrue;
        }
        if filtered
            .iter()
            .any(|p| matches!(p, StoragePredicate::IsFalse))
        {
            return StoragePredicate::IsFalse;
        }
        if filtered.len() == 1 {
            return filtered.remove(0);
        }
        StoragePredicate::And(filtered)
    }

    /// Combine predicates with OR.
    pub fn any(predicates: Vec<StoragePredicate>) -> StoragePredicate {
        let mut filtered: Vec<StoragePredicate> = predicates
            .into_iter()
            .filter(|p| !matches!(p, StoragePredicate::IsFalse))
            .collect();
        if filtered.is_empty() {
            return StoragePredicate::IsFalse;
        }
        if filtered
            .iter()
            .any(|p| matches!(p, StoragePredicate::IsTrue))
        {
            return StoragePredicate::IsTrue;
        }
        if filtered.len() == 1 {
            return filtered.remove(0);
        }
        StoragePredicate::Or(filtered)
    }
}
