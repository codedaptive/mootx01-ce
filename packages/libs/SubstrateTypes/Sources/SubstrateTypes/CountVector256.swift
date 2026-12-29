// CountVector256.swift
//
// Count-vector over the 256-bit fingerprint space, the stored
// object for the bundle algebra.
//
// For a set of member fingerprints, the count-vector holds, for each
// of the 256 bit positions, how many members have that bit set
// (`counts[j]` = c_j) together with the member count (`n`). The
// normalized profile p_j = c_j / n is the probability a random member
// lights bit j, equivalently the parameter of bit j's Bernoulli.
//
// Why this and not a majority-vote engram. The count-vector composes
// losslessly up a node tree: counts add and n adds, and a parent's
// count-vector equals the direct accumulation of every leaf under it,
// exactly, regardless of fold order. Majority-vote does not compose;
// the majority of children's majorities disagrees with the true
// majority of the pooled members. So the stored object is the count-
// vector, and the majority-vote engram that Hamming recall consumes is
// a read-time view obtained by thresholding 2*c_j > n. The honest
// statistic yields the engram for free; the engram cannot yield the
// statistic. This is the mergeability property that separates linear
// sketches from thresholded summaries, and it makes the bundle a
// conflict-free replicated data type by construction.
//
// The existing OR-reduce is the degenerate case of this same fold,
// where the per-bit accumulator saturates at one instead of counting.

import Foundation

/// Count-vector `(c, n)` over the 256-bit fingerprint space.
///
/// `counts` always has exactly 256 entries; `counts[j]` is the number
/// of accumulated members whose bit `j` is set. `n` is the member
/// count. The all-zero value (no members) is the fold identity.
///
/// Counts are `UInt32`; `accumulate` and `merge` use wrapping addition
/// (`&+=`), so a count wraps rather than traps on overflow. In practice
/// 4.3 billion members per vector is above any realistic node subtree
/// size, so wrap is not expected.
public struct CountVector256: Sendable, Equatable, Codable {

    /// Per-bit set counts, exactly 256 entries. `counts[j]` = c_j.
    public private(set) var counts: [UInt32]

    /// Member count. Equals the number of `accumulate` calls plus the
    /// `n` of every merged-in vector.
    public private(set) var n: UInt32

    /// The empty count-vector: all counts zero, `n` zero. This is the
    /// identity element of the fold and merge.
    public static let zero = CountVector256()

    /// Construct the empty count-vector.
    public init() {
        self.counts = [UInt32](repeating: 0, count: 256)
        self.n = 0
    }

    /// Construct from explicit counts and member count. `counts` must
    /// have exactly 256 entries. Used by callers that build a vector from
    /// counts they already hold (LocusKit's stored-bundle reader,
    /// SubstrateKernel's count fold) and by tests; normal construction is
    /// by `accumulate` or `merge`.
    public init(counts: [UInt32], n: UInt32) {
        precondition(counts.count == 256,
                     "CountVector256 requires exactly 256 counts")
        self.counts = counts
        self.n = n
    }

    private enum CodingKeys: String, CodingKey {
        case counts, n
    }

    /// Decodes a stored vector. Refuses a `counts` array without exactly
    /// 256 entries with `DecodingError.dataCorrupted` instead of trapping.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let counts = try container.decode([UInt32].self, forKey: .counts)
        guard counts.count == 256 else {
            throw DecodingError.dataCorruptedError(
                forKey: .counts, in: container,
                debugDescription: "counts must have exactly 256 entries")
        }
        self.counts = counts
        self.n = try container.decode(UInt32.self, forKey: .n)
    }

    // MARK: - Accumulation

    /// Fold one fingerprint into the vector: for each set bit, raise
    /// that bit's count by one, and raise `n` by one. This is the leaf
    /// step of the fold.
    public mutating func accumulate(_ fingerprint: Fingerprint256) {
        for blockIndex in 0..<4 {
            var word = fingerprint.block(at: blockIndex)
            let base = blockIndex * 64
            while word != 0 {
                let bit = word.trailingZeroBitCount
                counts[base + bit] &+= 1
                word &= word &- 1            // clear lowest set bit
            }
        }
        n &+= 1
    }

    // MARK: - Merge (the tree-fold step)

    /// Merge another count-vector into this one: add counts elementwise
    /// and add `n`. Commutative and associative, so folding a node's
    /// children in any order yields the same result, and the result
    /// equals the direct accumulation of every leaf under the node.
    public mutating func merge(_ other: CountVector256) {
        for j in 0..<256 {
            counts[j] &+= other.counts[j]
        }
        n &+= other.n
    }

    /// Functional merge. `a + b` is the count-vector whose counts are
    /// the elementwise sum and whose `n` is the sum of member counts.
    public static func + (lhs: CountVector256, rhs: CountVector256) -> CountVector256 {
        var result = lhs
        result.merge(rhs)
        return result
    }
}
