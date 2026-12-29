// PostgreSQLPredicateCompiler+Render.swift
//
// PostgreSQLPredicateCompiler predicate tree rendering.

import Foundation
import PersistenceKit

extension PostgreSQLPredicateCompiler {
    private static func renderRange(
        _ column: Column,
        comparison: String,
        value: TypedValue,
        textColumn: (String) -> Bool,
        bindings: inout [TypedValue]
    ) throws -> String {
        try validateSQLIdentifier(column.name)
        bindings.append(value)
        return "\"\(column.name)\"\(textColumn(column.name) ? " COLLATE \"C\"" : "") \(comparison) $\(bindings.count)"
    }

    // render throws so identifier-validation errors propagate up.
    static func render(
        _ p: StoragePredicate,
        textColumn: (String) -> Bool,
        bindings: inout [TypedValue]
    ) throws -> String {
        switch p {
        // Written into the SQL, binding nothing (`StoragePredicate.literal`);
        // the literal rendering is the one PostgreSQL index DDL already uses.
        case .literal(let inner): return "(" + (try inner.literalSQL()) + ")"
        case .and(let preds):
            if preds.isEmpty { return "TRUE" }
            return "(" + (try preds.map { try render($0, textColumn: textColumn, bindings: &bindings) }.joined(separator: " AND ")) + ")"
        case .or(let preds):
            if preds.isEmpty { return "FALSE" }
            return "(" + (try preds.map { try render($0, textColumn: textColumn, bindings: &bindings) }.joined(separator: " OR ")) + ")"
        case .not(let inner):
            return "(NOT \(try render(inner, textColumn: textColumn, bindings: &bindings)))"
        case .isTrue: return "TRUE"
        case .isFalse: return "FALSE"
        case .eq(let c, let v):
            try validateSQLIdentifier(c.name)
            bindings.append(v)
            return "\"\(c.name)\" = $\(bindings.count)"
        case .neq(let c, let v):
            try validateSQLIdentifier(c.name)
            bindings.append(v)
            return "\"\(c.name)\" <> $\(bindings.count)"
        case .lt(let c, let v):
            return try renderRange(c, comparison: "<", value: v, textColumn: textColumn, bindings: &bindings)
        case .lte(let c, let v):
            return try renderRange(c, comparison: "<=", value: v, textColumn: textColumn, bindings: &bindings)
        case .gt(let c, let v):
            return try renderRange(c, comparison: ">", value: v, textColumn: textColumn, bindings: &bindings)
        case .gte(let c, let v):
            return try renderRange(c, comparison: ">=", value: v, textColumn: textColumn, bindings: &bindings)
        case .isNull(let c):
            try validateSQLIdentifier(c.name)
            return "\"\(c.name)\" IS NULL"
        case .isNotNull(let c), .isText(let c):
            try validateSQLIdentifier(c.name)
            return "\"\(c.name)\" IS NOT NULL"
        case .in(let c, let values):
            try validateSQLIdentifier(c.name)
            if values.isEmpty { return "FALSE" }
            var placeholders: [String] = []
            for v in values {
                bindings.append(v)
                placeholders.append("$\(bindings.count)")
            }
            return "\"\(c.name)\" IN (\(placeholders.joined(separator: ", ")))"
        // PostgreSQL's LIKE compares case-sensitively and takes backslash as
        // its default escape, where the `StoragePredicate.like` rule is
        // SQLite's (ASCII case-insensitive, no default escape). So the column
        // is ASCII-folded with translate() and the pattern is rewritten here
        // under the rule into a folded pattern escaped with backslash: the
        // same rows SQLite and InMemory return. translate() keeps a btree
        // index on the column from serving the LIKE.
        case .like(let c, let pattern, let escape):
            try validateSQLIdentifier(c.name)
            // A pattern ending in a lone escape matches no row.
            guard let folded = postgresLikePattern(pattern, escape: escape) else { return "FALSE" }
            bindings.append(.text(folded))
            return "translate(\"\(c.name)\", '\(likeUpper)', '\(likeLower)') LIKE $\(bindings.count) ESCAPE '\\'"
        case .bitmaskAll(let c, let mask):
            try validateSQLIdentifier(c.name)
            bindings.append(.int(mask))
            bindings.append(.int(mask))
            return "(\"\(c.name)\" & $\(bindings.count - 1)) = $\(bindings.count)"
        case .bitmaskAny(let c, let mask):
            try validateSQLIdentifier(c.name)
            bindings.append(.int(mask))
            return "(\"\(c.name)\" & $\(bindings.count)) <> 0"
        case .bitmaskNone(let c, let mask):
            try validateSQLIdentifier(c.name)
            bindings.append(.int(mask))
            return "(\"\(c.name)\" & $\(bindings.count)) = 0"
        case .bitwiseEq(let c, let expected, let mask):
            try validateSQLIdentifier(c.name)
            bindings.append(.int(mask))
            bindings.append(.int(expected))
            return "(\"\(c.name)\" & $\(bindings.count - 1)) = $\(bindings.count)"
        }
    }
}
