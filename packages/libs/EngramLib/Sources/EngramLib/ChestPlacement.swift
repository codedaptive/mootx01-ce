// ChestPlacement.swift
//
// The chest placement key (ADR-026, LocusKit spec § 12): the Morton
// (Z-order) interleave of two bit orderings of a 256-bit fingerprint.
//
// WHY two orderings: ADR-026 D2 interleaves the natural bit ordering with
// one fixed permutation. Both orderings cover the same 256 bits, so each bit
// appears twice in the key, and its second copy is never the first key bit
// at which two keys differ (that bit is at min(2a, 2b+1), where a and b are
// the first differing positions in the natural and the permuted ordering).
// The key therefore sorts exactly as one fixed bit order (0, 41, 1, 138, 2,
// 235, ...) and has a single sort's locality. The permutation is pinned by
// the vectors.
//
// WHY Morton and not Hilbert: the same two orderings under a Hilbert curve
// are expected to give slightly better locality at slightly more code; that
// is a design expectation, and no measurement of it is recorded. A curve
// change could change the pinned keys; `words` is public, so callers can
// also depend on their bits.
//
// Determinism: the key, the permutation and the bin cuts are pinned by the
// vectors in EngramLibTests+Fixtures.swift and engram_lib_tests.rs; both
// ports must agree.

import SubstrateTypes

public enum ChestPlacement {
    /// A chest at or above this many drawers owes its room a re-bin.
    public static let capacity = 500
    /// A re-bin deals chests to this size.
    public static let fill = 250

    /// Ordering B's bit for ordering A's bit `i`: an affine bijection on
    /// 0..<256 (97 is odd, so coprime with 256). Pinned by the vectors;
    /// changing it can change placement keys and re-bin estates.
    @inlinable
    public static func permutation(_ i: Int) -> Int {
        (i &* 97 &+ 41) & 255
    }

    /// Bit `i` of the fingerprint, where bit 0 is the most significant bit
    /// of `block0` and bit 255 the least significant bit of `block3`.
    @inlinable
    static func bit(_ f: Fingerprint256, _ i: Int) -> UInt64 {
        let block: UInt64
        switch i >> 6 {
        case 0: block = f.block0
        case 1: block = f.block1
        case 2: block = f.block2
        default: block = f.block3
        }
        return (block >> UInt64(63 - (i & 63))) & 1
    }

    /// The placement key: key bit 2i is fingerprint bit i, key bit 2i+1 is
    /// fingerprint bit `permutation(i)`, bit 0 most significant.
    public static func key(_ fingerprint: Fingerprint256) -> MortonKey {
        var words = [UInt64](repeating: 0, count: 8)
        for i in 0..<256 {
            let a = bit(fingerprint, i)
            let b = bit(fingerprint, permutation(i))
            let pa = 2 * i, pb = 2 * i + 1
            words[pa >> 6] |= a << UInt64(63 - (pa & 63))
            words[pb >> 6] |= b << UInt64(63 - (pb & 63))
        }
        return MortonKey(words: words)
    }

    /// Deal keys already in ascending order into runs of up to `fill` keys:
    /// return the bounds and count of each run. Empty input gives no
    /// ranges. `fill` must be positive; a zero or negative value traps.
    public static func deal<Key>(sortedKeys: [Key], fill: Int) -> [KeyRange<Key>] {
        precondition(fill > 0, "fill must be positive")
        var ranges: [KeyRange<Key>] = []
        var start = 0
        while start < sortedKeys.count {
            let end = min(start + fill, sortedKeys.count)
            ranges.append(KeyRange(low: sortedKeys[start], high: sortedKeys[end - 1], count: end - start))
            start = end
        }
        return ranges
    }

    /// The index of the range whose `low ... high` holds `key`, by binary
    /// search over ranges in ascending order; nil when the key falls below
    /// the first low, above the last high, or in a gap between ranges.
    public static func rangeIndex<Key>(of key: Key, in ranges: [KeyRange<Key>]) -> Int? {
        var lo = 0, hi = ranges.count - 1
        while lo <= hi {
            let mid = (lo + hi) / 2
            let r = ranges[mid]
            if key < r.low { hi = mid - 1 }
            else if key > r.high { lo = mid + 1 }
            else { return mid }
        }
        return nil
    }
}
