// MortonKey.swift
//
// A 512-bit chest placement key (ADR-026, LocusKit spec § 12); see
// ChestPlacement.swift for how it is built.

import Foundation

/// A 512-bit placement key, eight words, most significant word first.
/// Ordered lexicographically by word, so `<` is the numeric order of the
/// 512-bit value.
public struct MortonKey: Hashable, Sendable, Comparable {
    public let words: [UInt64]

    /// Wrap eight words, most significant first. Traps unless
    /// `words.count == 8`.
    public init(words: [UInt64]) {
        precondition(words.count == 8, "MortonKey is eight 64-bit words")
        self.words = words
    }

    public static func < (lhs: MortonKey, rhs: MortonKey) -> Bool {
        lhs.words.lexicographicallyPrecedes(rhs.words)
    }

    /// The key as 128 lowercase hex characters, most significant word first:
    /// the low key that a chest name starts with (LocusKit spec § 12). Fixed width
    /// and lowercase so string order equals key order, which is what lets a
    /// room's chests be sorted by name.
    public var hex: String {
        words.map { String(format: "%016llx", $0) }.joined()
    }

    /// The key a `hex` name denotes; nil unless it is exactly 128 ASCII hex
    /// digits (0-9, a-f, A-F, either case). A sign, a space, or any other
    /// byte gives nil.
    public init?(hex: String) {
        // Check the UTF-8 bytes, not Characters, and parse them directly
        // rather than through `UInt64(_:radix:)`: that parser accepts a
        // leading "+" or "-", so "-000000000000000" would parse as zero.
        let bytes = hex.utf8
        guard bytes.count == 128 else { return nil }
        var words: [UInt64] = []
        words.reserveCapacity(8)
        var word: UInt64 = 0
        for (index, byte) in bytes.enumerated() {
            guard let nibble = Self.hexDigitValue(byte) else { return nil }
            word = (word << 4) | UInt64(nibble)
            if index % 16 == 15 {
                words.append(word)
                word = 0
            }
        }
        self.words = words
    }

    /// The value of one ASCII hex digit, or nil for any other byte.
    private static func hexDigitValue(_ byte: UInt8) -> UInt8? {
        switch byte {
        case UInt8(ascii: "0")...UInt8(ascii: "9"): return byte - UInt8(ascii: "0")
        case UInt8(ascii: "a")...UInt8(ascii: "f"): return byte - UInt8(ascii: "a") + 10
        case UInt8(ascii: "A")...UInt8(ascii: "F"): return byte - UInt8(ascii: "A") + 10
        default: return nil
        }
    }
}
