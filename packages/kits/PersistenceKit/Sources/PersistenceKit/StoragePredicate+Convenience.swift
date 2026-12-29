// StoragePredicate+Convenience.swift
//
// StoragePredicate builders: AND/OR combinators and the LIKE literal escape.

import Foundation

public extension StoragePredicate {
    /// Convenience: combine predicates with AND, short-circuiting
    /// trivial cases.
    static func all(_ predicates: [StoragePredicate]) -> StoragePredicate {
        let filtered = predicates.filter {
            if case .isTrue = $0 { return false }
            return true
        }
        if filtered.isEmpty { return .isTrue }
        if filtered.count == 1 { return filtered[0] }
        if filtered.contains(where: { if case .isFalse = $0 { return true }; return false }) {
            return .isFalse
        }
        return .and(filtered)
    }

    /// Convenience: combine predicates with OR.
    static func any(_ predicates: [StoragePredicate]) -> StoragePredicate {
        let filtered = predicates.filter {
            if case .isFalse = $0 { return false }
            return true
        }
        if filtered.isEmpty { return .isFalse }
        if filtered.count == 1 { return filtered[0] }
        if filtered.contains(where: { if case .isTrue = $0 { return true }; return false }) {
            return .isTrue
        }
        return .or(filtered)
    }

    /// `text` with every `%`, `_` and `escape` scalar preceded by `escape`, so
    /// that `.like(column, escapeLikeLiteral(text, escape: e), escape: e)`
    /// matches `text` literally (ASCII case aside), and
    /// `"%" + escapeLikeLiteral(text, escape: e) + "%"` matches values that
    /// contain it.
    static func escapeLikeLiteral(_ text: String, escape: Unicode.Scalar) -> String {
        var out = String.UnicodeScalarView()
        for scalar in text.unicodeScalars {
            if scalar == "%" || scalar == "_" || scalar == escape {
                out.append(escape)
            }
            out.append(scalar)
        }
        return String(out)
    }
}
