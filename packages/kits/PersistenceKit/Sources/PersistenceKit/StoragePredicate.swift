// StoragePredicate.swift
//
// StoragePredicate tree for the PersistenceKit storage surface.
// Closed enum, three operator families: logical, comparison, bitmap.
// BitmapEvaluator compiles Filter → StoragePredicate; backend compiles
// StoragePredicate → backend-native SQL. PersistenceKit treats predicates
// as opaque except for compilation.

import Foundation

public indirect enum StoragePredicate: Sendable {
    // Logical
    case and([StoragePredicate])
    case or([StoragePredicate])
    case not(StoragePredicate)
    case isTrue
    case isFalse

    // Comparison
    case eq(Column, TypedValue)
    case neq(Column, TypedValue)
    case lt(Column, TypedValue)
    case lte(Column, TypedValue)
    case gt(Column, TypedValue)
    case gte(Column, TypedValue)
    case isNull(Column)
    case isNotNull(Column)
    case isText(Column)
    case `in`(Column, [TypedValue])
    /// `column LIKE pattern`, with an optional escape character. Every
    /// backend applies one rule, SQLite's built-in LIKE: `%` matches any run
    /// of characters and `_` exactly one (Unicode scalars, newlines
    /// included), ASCII letters compare case-insensitively and every other
    /// scalar exactly (no Unicode case folding), and the match covers the
    /// whole value. With an `escape`, the escape makes the scalar after it
    /// literal; it is checked before the wildcards, so an escape of `%` or
    /// `_` stops that scalar being a wildcard, and a pattern ending in a lone
    /// escape matches no row. A NULL never matches. The rule is
    /// for text columns: on another column type the backends differ (SQLite
    /// matches the value's text form, InMemory never matches, PostgreSQL
    /// refuses the statement). Use
    /// `escapeLikeLiteral(_:escape:)` to match a literal string.
    case like(Column, String, escape: Unicode.Scalar? = nil)

    // Bitmap (Int64 columns only)
    case bitmaskAll(Column, mask: Int64)
    case bitmaskAny(Column, mask: Int64)
    case bitmaskNone(Column, mask: Int64)
    case bitwiseEq(Column, expected: Int64, mask: Int64)

    // Rendering
    case literal(StoragePredicate)
}
