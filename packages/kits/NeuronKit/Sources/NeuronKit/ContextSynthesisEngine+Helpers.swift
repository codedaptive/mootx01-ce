// ContextSynthesisEngine+Helpers.swift
//
// Counting and tokenising helpers of `ContextSynthesisEngine` (ContextSynthesisEngine.swift).

import Foundation
import GeniusLocusKit
import LocusKit

extension ContextSynthesisEngine {
    // MARK: - private helpers

    /// Most frequent element in a sequence, ties broken by first
    /// appearance. Nil for an empty sequence.
    static func mostFrequent<T: Hashable>(_ values: [T]) -> T? {
        guard !values.isEmpty else { return nil }
        var counts: [T: Int] = [:]
        var firstSeen: [T: Int] = [:]
        var order = 0
        for v in values {
            counts[v, default: 0] += 1
            if firstSeen[v] == nil {
                firstSeen[v] = order
                order += 1
            }
        }
        return counts.max { lhs, rhs in
            if lhs.value != rhs.value { return lhs.value < rhs.value }
            return (firstSeen[lhs.key] ?? Int.max) > (firstSeen[rhs.key] ?? Int.max)
        }?.key
    }

    /// Lowercase alphanumeric tokens. Splits on any non-letter,
    /// non-digit character so behaviour is locale-free and identical
    /// across versions for the ASCII conformance vectors used in tests.
    static func tokens(_ s: String) -> [String] {
        s.lowercased()
            .split(whereSeparator: { !($0.isLetter || $0.isNumber) })
            .map(String.init)
    }
}
