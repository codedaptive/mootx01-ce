// MortonKeyTests.swift
//
// Covers MortonKey's hex form and its strict hex parsing.

import Testing
@testable import EngramLib

extension EngramLibTests {

    @Test("morton key hex: 128 lowercase characters, round-trips, orders as the key does")
    func mortonKeyHex() {
        let key = MortonKey(words: Self.vecKey)
        let hex = key.hex
        #expect(hex.count == 128)
        #expect(hex.hasPrefix("0153494b6173682fc097888fa0b6f9be"))
        #expect(MortonKey(hex: hex) == key)
        #expect(MortonKey(hex: hex.uppercased()) == key)
        #expect(MortonKey(hex: String(hex.dropLast())) == nil)
        #expect(MortonKey(hex: String(repeating: "g", count: 128)) == nil)
        let zero = MortonKey(words: [UInt64](repeating: 0, count: 8))
        #expect(zero.hex == String(repeating: "0", count: 128))
        #expect(zero.hex < hex && zero < key)
    }

    @Test("morton key hex: only 128 ASCII hex digits parse, either case; sign prefixes, spaces and non-ASCII are nil")
    func mortonKeyHexStrictDigits() {
        let key = MortonKey(words: Self.vecKey)
        let hex = key.hex
        let chars = Array(hex)
        // Replaces the Characters in `range` with `replacement`. Every variant
        // keeps the length at 128 Characters, so only the digit check can reject it.
        func splice(_ range: Range<Int>, _ replacement: String) -> String {
            String(chars[0..<range.lowerBound]) + replacement + String(chars[range.upperBound...])
        }
        // The sign cases pin why init?(hex:) checks bytes rather than calling
        // UInt64(_:radix:): that parser accepts a leading "+" or "-" on a
        // 16-character chunk, so a sign at a chunk's first position would parse
        // as a number ("+0...1" is 1, "-0...0" is 0). Anything but a hex digit
        // must be nil, whatever its position.
        #expect(MortonKey(hex: splice(0..<1, "+")) == nil,
                "chunk 0 (offset 0): leading + parsed as a number")
        #expect(MortonKey(hex: splice(48..<49, "+")) == nil,
                "chunk 3 (offset 48): leading + parsed as a number")
        #expect(MortonKey(hex: splice(80..<96, "-" + String(repeating: "0", count: 15))) == nil,
                "chunk 5 (offset 80..95): leading - over zeros parsed as 0")
        // A space is not an ASCII hex digit, so the byte check rejects it at a chunk start.
        #expect(MortonKey(hex: splice(32..<33, " ")) == nil,
                "chunk 2 (offset 32): leading space")
        // A '+' in the middle of a chunk is not a hex digit either. The cases above
        // cover a leading sign; this one pins a sign at any other position.
        #expect(MortonKey(hex: splice(70..<71, "+")) == nil,
                "chunk 4 (offset 70): + inside a chunk")
        // 127 hex digits plus U+00E9: 128 Characters but 129 UTF-8 bytes. A
        // Character-count check would pass this name; the byte-count guard in
        // init?(hex:) returns nil.
        #expect(MortonKey(hex: String(hex.dropLast()) + "\u{00E9}") == nil,
                "127 hex digits then e-acute: 128 Characters but 129 UTF-8 bytes")
        // This passes the byte-count guard, so the per-byte digit check must reject it.
        let nonASCII = String(repeating: "0", count: 126) + "\u{00E9}"
        #expect(nonASCII.utf8.count == 128)
        #expect(MortonKey(hex: nonASCII) == nil)
        // Case is not part of the contract: alternating upper and lower parses to the same key.
        let mixed = String(chars.enumerated().map { index, c in
            index % 2 == 0 ? Character(c.uppercased()) : Character(c.lowercased())
        })
        #expect(MortonKey(hex: mixed) == key,
                "alternating case parses to the same key")
    }
}
