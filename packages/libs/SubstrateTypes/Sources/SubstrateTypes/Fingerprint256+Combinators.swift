// Fingerprint256+Combinators.swift

import Foundation

// MARK: - Block combinators
//
// The four-block unroll repeats across ORReduce, BitwiseArithmetic,
// Hamming, and the scalar kernels. In APL it is one expression; these
// combinators state it once, and the reductions below build on them.
//
// All operations are pure on the four `UInt64` blocks. No kernel dispatch
// happens here; kernel backends may accelerate consumers of these operations.

extension Fingerprint256 {

    /// Apply a binary block operation pairwise across two
    /// fingerprints. The operator is invoked on each of the four
    /// `(self.blockN, other.blockN)` pairs.
    ///
    /// Used to express intersect, difference, and the XOR step of
    /// Hamming distance.
    @inlinable
    public func zip4(_ other: Fingerprint256,
                     _ op: (UInt64, UInt64) -> UInt64) -> Fingerprint256 {
        return Fingerprint256(
            block0: op(self.block0, other.block0),
            block1: op(self.block1, other.block1),
            block2: op(self.block2, other.block2),
            block3: op(self.block3, other.block3)
        )
    }

    /// Reduce a sequence of fingerprints with a binary block
    /// operator. The starting accumulator is `Fingerprint256.zero`,
    /// which is the identity for `|` and `^`. Do not pass `&` here:
    /// its identity is all ones, so seeding with zero makes every
    /// result zero, empty or not.
    @inlinable
    public static func reduce4<S: Sequence>(
        _ xs: S,
        _ op: (UInt64, UInt64) -> UInt64
    ) -> Fingerprint256 where S.Element == Fingerprint256 {
        return xs.reduce(Fingerprint256.zero) { acc, x in acc.zip4(x, op) }
    }

    /// Apply a unary block operation to each of the four blocks.
    /// Used for negation, shifting, and complement patterns.
    @inlinable
    public func map4(_ op: (UInt64) -> UInt64) -> Fingerprint256 {
        return Fingerprint256(
            block0: op(self.block0),
            block1: op(self.block1),
            block2: op(self.block2),
            block3: op(self.block3)
        )
    }

    /// Population count over all 256 bits.
    ///
    /// Used by `Hamming.distance` on the full-fingerprint path.
    @inlinable
    public func popcount() -> Int {
        return self.block0.nonzeroBitCount
             + self.block1.nonzeroBitCount
             + self.block2.nonzeroBitCount
             + self.block3.nonzeroBitCount
    }

    // MARK: - Batch siblings
    //
    // Vectorize across rows rather than across blocks, for ML inference
    // and retrieval workloads.

    /// Pairwise zip4 across two equal-length arrays of fingerprints.
    /// Returns `[]` when the arrays differ in length (caller-defensive;
    /// in debug builds this asserts).
    @inlinable
    public static func zip4Batch(
        _ a: [Fingerprint256],
        _ b: [Fingerprint256],
        _ op: (UInt64, UInt64) -> UInt64
    ) -> [Fingerprint256] {
        assert(a.count == b.count,
               "Fingerprint256.zip4Batch requires equal-length inputs")
        guard a.count == b.count else { return [] }
        var out = [Fingerprint256]()
        out.reserveCapacity(a.count)
        for i in 0..<a.count {
            out.append(a[i].zip4(b[i], op))
        }
        return out
    }

    /// map4 across an array of fingerprints.
    @inlinable
    public static func map4Batch(
        _ xs: [Fingerprint256],
        _ op: (UInt64) -> UInt64
    ) -> [Fingerprint256] {
        var out = [Fingerprint256]()
        out.reserveCapacity(xs.count)
        for x in xs {
            out.append(x.map4(op))
        }
        return out
    }
}
