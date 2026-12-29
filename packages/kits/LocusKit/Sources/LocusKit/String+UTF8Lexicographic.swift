// String+UTF8Lexicographic.swift
//
// Byte-order string comparison for canonical key ordering (the tunnel
// review ledger codec).

import Foundation

// MARK: - Byte-order string comparison

extension String {
    /// UTF-8 byte-lexicographic strict less-than — matches Rust
    /// `String::cmp` and SQLite BINARY collation. Swift's `<` compares
    /// after Unicode normalization and MUST NOT be used for canonical
    /// key ordering (same rule as PredicateEvaluator's text compare).
    func utf8Lexicographic(_ other: String) -> Bool {
        var a = self.utf8.makeIterator()
        var b = other.utf8.makeIterator()
        while true {
            switch (a.next(), b.next()) {
            case (nil, nil): return false
            case (nil, _): return true
            case (_, nil): return false
            case (let x?, let y?):
                if x != y { return x < y }
            }
        }
    }
}
