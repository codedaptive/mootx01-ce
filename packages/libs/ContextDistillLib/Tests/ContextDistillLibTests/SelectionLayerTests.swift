// SelectionLayerTests.swift
// Guard and matching tests for sourceOccurrences.

import Testing
@testable import ContextDistillLib
import Foundation


// MARK: - sourceOccurrences guard tests

/// A value longer than the source returns [] without trapping.
@Test("sourceOccurrences — value longer than source returns empty (db238897 guard)")
func sourceOccurrences_valueLongerThanSource() {
    // Source: "Hi" (2 scalars); value: "Hello" (5 scalars) — valLen > n.
    // The guard `valLen > 0, valLen <= n` in sourceOccurrences returns [] before any scan.
    let scalars = Array("Hi".unicodeScalars)
    let result = sourceOccurrences(scalars: scalars, value: "Hello")
    #expect(result.isEmpty, "value longer than source must return [] not trap")
}

/// An empty value returns [].
@Test("sourceOccurrences — empty value returns empty (db238897 guard)")
func sourceOccurrences_emptyValue() {
    let scalars = Array("Hello world".unicodeScalars)
    let result = sourceOccurrences(scalars: scalars, value: "")
    #expect(result.isEmpty, "empty value must return []")
}

/// Parity with Rust test_source_occurrences_basic: "world" in "Hello world" → [(6,11)].
@Test("sourceOccurrences — basic match parity with Rust oracle (db238897)")
func sourceOccurrences_basicMatchParityRust() {
    let scalars = Array("Hello world".unicodeScalars)
    let result = sourceOccurrences(scalars: scalars, value: "world")
    #expect(result.count == 1)
    #expect(result[0].start == 6)
    #expect(result[0].end == 11)
}

/// Oracle: re.finditer(r"(?<![\w])Paris(?![\w])", "éParis Paris", re.IGNORECASE) gives only (7, 12).
/// "é" is a Python \w character, so the lookbehind rejects the "Paris" at index 1.
@Test("sourceOccurrences — non-ASCII letter before the value is a word character")
func sourceOccurrences_nonASCIILetterBeforeValue() {
    let scalars = Array("éParis Paris".unicodeScalars)
    let result = sourceOccurrences(scalars: scalars, value: "Paris")
    #expect(result.map { [$0.start, $0.end] } == [[7, 12]])
}
