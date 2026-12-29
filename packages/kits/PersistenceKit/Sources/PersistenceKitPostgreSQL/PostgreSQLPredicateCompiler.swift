// PostgreSQLPredicateCompiler.swift
//
// StoragePredicate → parameterized SQL with positional bindings.
// PostgreSQL uses $1, $2, ... parameter syntax.
//
// Column-name validation: every predicate case that
// interpolates a column name into SQL calls `validateSQLIdentifier` (the one
// validator, in PersistenceKit core) before building the fragment. The
// `compile` entry point throws so callers propagate rejection.

import Foundation
import PersistenceKit

enum PostgreSQLPredicateCompiler {

    /// Compile `predicate` to a parameterized PostgreSQL WHERE clause.
    /// `textColumn` selects columns for byte-order range comparisons; its
    /// default leaves comparisons under the database collation.
    ///
    /// Throws `StorageError.invalidIdentifier` if any column name in the
    /// predicate tree contains characters outside `[A-Za-z_][A-Za-z0-9_]*`.
    /// All bindings are safe (bound values, never interpolated); only column
    /// identifiers are validated here.
    static func compile(
        _ predicate: StoragePredicate,
        textColumn: (String) -> Bool = { _ in false }
    ) throws -> CompiledPostgreSQLPredicate {
        var bindings: [TypedValue] = []
        let sql = try render(predicate, textColumn: textColumn, bindings: &bindings)
        return CompiledPostgreSQLPredicate(sql: sql, bindings: bindings)
    }

    /// The ASCII capitals and their lower-case forms, for the translate() that
    /// folds a LIKE column to SQLite's case rule. translate() maps character
    /// by character, so only these 26 change and every non-ASCII letter
    /// compares exactly, as SQLite's LIKE does (PostgreSQL's lower() and ILIKE
    /// would fold by locale).
    static let likeUpper = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    static let likeLower = "abcdefghijklmnopqrstuvwxyz"

    /// `pattern` under the `StoragePredicate.like` rule, rewritten for
    /// `translate(column, ...) LIKE $n ESCAPE '\'`: every literal ASCII-folded
    /// (the column is folded the same way), a literal `%`, `_` or `\` written
    /// behind a backslash, the wildcards bare. `nil` when the pattern ends in a
    /// lone escape, which matches no row. `ESCAPE '\'` is one backslash under
    /// standard_conforming_strings, PostgreSQL's default since 9.1.
    static func postgresLikePattern(_ pattern: String, escape: Unicode.Scalar?) -> String? {
        guard let tokens = LikeMatcher.tokens(pattern, escape: escape) else { return nil }
        var out = String.UnicodeScalarView()
        for token in tokens {
            switch token {
            case .anyRun: out.append("%")
            case .anyOne: out.append("_")
            case .literal(let scalar):
                let folded = LikeMatcher.fold(scalar)
                if folded == "%" || folded == "_" || folded == "\\" { out.append("\\") }
                out.append(folded)
            }
        }
        return String(out)
    }
}
