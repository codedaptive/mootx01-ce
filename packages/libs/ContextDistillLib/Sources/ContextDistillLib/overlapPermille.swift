// Intent-span selection layer (distill_plus_converter.py): term-set overlap in permille.

import Foundation

// MARK: - overlapPermille

/// Returns the Jaccard overlap in permille (0-1000) between two term sets.
///
/// Mirrors Python's ``len(left & right) * 1000 // len(left | right)``.
/// The union count is |left| + |right| - |intersection|, without allocating a set.
/// Python // is floor division and Swift / truncates toward zero; the operands are non-negative, so both give the same result.
func overlapPermille(_ left: Set<String>, _ right: Set<String>) -> Int {
    guard !left.isEmpty, !right.isEmpty else { return 0 }
    let intersection = left.reduce(0) { $0 + (right.contains($1) ? 1 : 0) }
    let union = left.count + right.count - intersection
    return intersection * 1000 / union
}
