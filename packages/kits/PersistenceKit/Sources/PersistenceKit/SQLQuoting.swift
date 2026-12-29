// SQLQuoting.swift
//
// The one SQL quoter (SPEC I-21a). Every backend (core literal rendering,
// SQLite, PostgreSQL) uses it for text that can hold a quote: text values,
// file paths, the row-crypto key identifier, and every table name written
// into SQL. It is public so kits and apps above PersistenceKit
// that write their own SQL quote through it rather than carrying a copy.
// Table names are validated by `validateSQLIdentifier` (SPEC I-21) at
// registration and quoted here as well. Row, predicate and dataset column names
// are checked by `validateSQLIdentifier` and then wrapped in `"` directly.
// Column names in the CREATE TABLE DDL that the schema emitters write are wrapped
// in `"` directly and are not checked by `validateSQLIdentifier`, so this file
// does not guard them. UUID and timestamp literals are hex digits, hyphens,
// digits and ISO 8601 punctuation, wrapped in `'` directly.
// Output follows SPEC I-21a; the I-21a shared vector set pins the bytes.

/// Quoting for text written into SQL: a single-quoted string literal and a
/// double-quoted identifier, each with its quote doubled.
///
/// The doubling compares Unicode scalars, not `Character`s. A quote followed
/// by a combining mark (`'` + U+0301) is one `Character` that is not equal to
/// `'`, so a `Character`-based `replacingOccurrences(of: "'", with: "''")`
/// leaves that quote single and the literal closes early: broken SQL, or SQL
/// a caller's text can extend. SQLite and PostgreSQL tokenize bytes, so every
/// quote byte must be doubled.
///
/// Quoting makes any text safe to embed; it does not validate it. A name that
/// must also be a well-formed identifier goes through `validateSQLIdentifier`
/// (SPEC I-21) as well.
public enum SQLQuoting {
    /// Returns `text` as a SQL string literal: wrapped in `'`, every `'`
    /// scalar doubled. A `"` is not special inside a string literal and is
    /// left as is.
    ///
    /// - Parameter text: Any text; it may be empty or hold quotes.
    /// - Returns: The literal, ready to embed in a statement.
    public static func stringLiteral(_ text: String) -> String {
        "'" + doublingEvery(Unicode.Scalar(0x27), in: text) + "'"
    }

    /// Returns `name` as a SQL identifier: wrapped in `"`, every `"` scalar
    /// doubled. A `'` is not special inside an identifier and is left as is.
    ///
    /// - Parameter name: A table, column or other object name; it may hold
    ///   quotes.
    /// - Returns: The quoted identifier, ready to embed in a statement.
    public static func identifier(_ name: String) -> String {
        "\"" + doublingEvery(Unicode.Scalar(0x22), in: name) + "\""
    }

    /// `text` with every `quote` scalar written twice, walking scalars so a
    /// combining mark after the quote cannot hide it.
    private static func doublingEvery(_ quote: Unicode.Scalar, in text: String) -> String {
        var out = String.UnicodeScalarView()
        for scalar in text.unicodeScalars {
            out.append(scalar)
            if scalar == quote { out.append(scalar) }
        }
        return String(out)
    }
}
