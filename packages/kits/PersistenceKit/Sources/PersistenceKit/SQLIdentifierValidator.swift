// SQLIdentifierValidator.swift
//
// The one SQL identifier validator (SPEC I-21). Registration reaches it on
// every backend (SQLite, PostgreSQL, InMemory) through
// `SchemaDeclaration.validateTableNames`, which checks every table name, every
// column name and every index name a declaration or a migration carries before
// any SQL runs. Every row, predicate, ORDER BY and dataset site that
// interpolates a name calls it again, the table name included (the row stores'
// insert, upsert and update re-validate the table they write to). There is no
// per-backend copy of the rule. The DDL emitters quote every declared table,
// column and index name through `SQLQuoting.identifier` as well.
//
// THE RULE: non-empty; the first Unicode scalar is in [A-Za-z_]; every further
// scalar is in [A-Za-z0-9_]. ASCII only.
//
// WHY QUOTING ALONE IS NOT ENOUGH. `SQLQuoting.identifier` doubles every `"`
// scalar, so a quoted name cannot close its own delimiter. That keeps the
// statement well formed, but it does not make the name a good identifier. A
// name that held a quote, a space, a dot or a semicolon would still be created
// as an object whose spelling no other statement, tool or dump can be trusted
// to carry through unquoted, and a name such as `q"` + U+0301 (a quote followed
// by a combining mark, one `Character` that is not `"`) is exactly the shape
// that has slipped past `Character`-based escaping before. Refusing the name at
// registration keeps every later statement and trigger name derived from it
// inside a closed alphabet. Quoting stays on as the second layer: every
// table, column and index name in the DDL goes through
// `SQLQuoting.identifier`.
//
// WHY ASCII. SQLite and PostgreSQL accept many non-ASCII identifier letters, but
// they disagree about which, PostgreSQL case-folds and normalises them under the
// database encoding, and the Rust port walks bytes of the same declaration. A
// non-ASCII letter (U+00E9, or the fullwidth U+FF41 that looks like `a`) would
// name one table on one backend or port and two on another. The ASCII subset is
// the one set all backends and both ports accept and fold identically. The scan
// walks `unicodeScalars`, not `Character`s, so a combining mark glued to a
// letter or quote is seen as its own scalar and refused.

/// Validate a caller-supplied SQL identifier: a table name, a column name
/// (declared, row, predicate, ORDER BY and dataset columns) or an index name.
///
/// Accepts only names matching `[A-Za-z_][A-Za-z0-9_]*`, ASCII only. This is
/// the single validation rule for every backend; see the file comment for why
/// double-quoting alone is not sufficient and why the rule is ASCII.
///
/// - Parameter name: The identifier to check.
/// - Throws: `StorageError.invalidIdentifier(name:)` carrying `name` unchanged
///   for an empty name or any name outside the safe set.
public func validateSQLIdentifier(_ name: String) throws {
    guard !name.isEmpty else {
        throw StorageError.invalidIdentifier(name: name)
    }
    for (index, scalar) in name.unicodeScalars.enumerated() {
        let isLetterOrUnderscore = (scalar >= "A" && scalar <= "Z")
            || (scalar >= "a" && scalar <= "z")
            || scalar == "_"
        // A digit is legal everywhere except the first position.
        let isDigit = scalar >= "0" && scalar <= "9"
        guard isLetterOrUnderscore || (index > 0 && isDigit) else {
            throw StorageError.invalidIdentifier(name: name)
        }
    }
}
