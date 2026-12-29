// LikeMatcher.swift

import Foundation

/// The `StoragePredicate.like` rule, in one place for every backend that does
/// not run SQLite's own LIKE.
package enum LikeMatcher {
    /// SQLite's LIKE case rule: ASCII `A`-`Z` fold to `a`-`z`; every other
    /// scalar, non-ASCII letters included, compares exactly.
    package static func fold(_ scalar: Unicode.Scalar) -> Unicode.Scalar {
        guard scalar.value >= 0x41 && scalar.value <= 0x5A else { return scalar }
        return Unicode.Scalar(scalar.value + 0x20) ?? scalar
    }

    /// Read `pattern` into tokens, the escape checked before the wildcards.
    /// `nil` when the pattern ends in a lone escape, which matches no row
    /// (SQLite's answer for it).
    package static func tokens(_ pattern: String, escape: Unicode.Scalar?) -> [LikeToken]? {
        var tokens: [LikeToken] = []
        var iterator = pattern.unicodeScalars.makeIterator()
        while let scalar = iterator.next() {
            if scalar == escape {
                guard let next = iterator.next() else { return nil }
                tokens.append(.literal(next))
            } else if scalar == "%" {
                tokens.append(.anyRun)
            } else if scalar == "_" {
                tokens.append(.anyOne)
            } else {
                tokens.append(.literal(scalar))
            }
        }
        return tokens
    }

    /// Whether `text` matches `pattern` under the rule. Walks Unicode scalars,
    /// not `Character`s: SQLite's `_` is one UTF-8 character, and a grapheme
    /// cluster can hold several.
    package static func matches(_ text: String, pattern: String, escape: Unicode.Scalar?) -> Bool {
        guard let tokens = tokens(pattern, escape: escape) else { return false }
        let text = Array(text.unicodeScalars)
        // Greedy match with one backtrack point: on a mismatch, retry from the
        // latest `%` with it covering one more scalar. A later `%` replaces the
        // point, so the walk is O(text * pattern) at worst, with no recursion.
        var t = 0
        var p = 0
        // (token index after the latest `%`, text index that `%` resumes from)
        var resume: (after: Int, at: Int)?
        while t < text.count {
            var step = false
            if p < tokens.count {
                switch tokens[p] {
                case .anyRun:
                    resume = (p + 1, t)
                    p += 1
                    continue
                case .anyOne:
                    step = true
                case .literal(let scalar):
                    step = fold(scalar) == fold(text[t])
                }
            }
            if step {
                t += 1
                p += 1
            } else if let point = resume {
                p = point.after
                t = point.at + 1
                resume = (point.after, point.at + 1)
            } else {
                return false
            }
        }
        return tokens[p...].allSatisfy { $0 == .anyRun }
    }
}
