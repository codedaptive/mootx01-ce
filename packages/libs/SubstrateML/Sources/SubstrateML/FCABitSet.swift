// FCABitSet.swift
//
// Part of bounded Formal Concept Analysis; the overview is in FormalConceptAnalysis.swift.

import Foundation
import SubstrateTypes

// MARK: - Bitset

/// Minimal fixed-width bitset over `UInt64` words. Internal so the
/// context, the miner, and the tests share one implementation.
internal struct FCABitSet: Sendable, Equatable {
    private(set) var words: [UInt64]
    let bitCount: Int

    /// All-zero (default) or all-one over exactly `bitCount` bits.
    /// The trailing partial word is masked on the all-set path so
    /// iteration and popcount never see phantom bits.
    init(bitCount: Int, allSet: Bool = false) {
        self.bitCount = bitCount
        let wordCount = (bitCount + 63) / 64
        if allSet {
            var words = Array(repeating: ~UInt64(0), count: wordCount)
            let trailing = bitCount % 64
            if trailing != 0, wordCount > 0 {
                words[wordCount - 1] = (UInt64(1) << trailing) - 1
            }
            self.words = words
        } else {
            self.words = Array(repeating: 0, count: wordCount)
        }
    }

    mutating func set(_ bit: Int) {
        words[bit / 64] |= UInt64(1) << (bit % 64)
    }

    mutating func formIntersection(_ other: FCABitSet) {
        for i in 0..<words.count {
            words[i] &= other.words[i]
        }
    }

    /// Number of set bits.
    var popcount: Int {
        words.reduce(0) { $0 + $1.nonzeroBitCount }
    }

    /// Set bit positions, ascending — the deterministic iteration
    /// order every sorted-array boundary derives from.
    var setBits: [Int] {
        var bits: [Int] = []
        bits.reserveCapacity(popcount)
        for (w, var word) in words.enumerated() {
            while word != 0 {
                let bit = word.trailingZeroBitCount
                bits.append(w * 64 + bit)
                word &= word - 1
            }
        }
        return bits
    }
}
