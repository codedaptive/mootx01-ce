// ScalarQuotingTests.swift
//
// Quoting and escaping decisions are made per Unicode scalar, the way the Rust
// port (`char` / byte comparisons) makes them. Swift's String operations
// (`contains`, `==`, `Array(string)`) work per Character (grapheme cluster), so
// a per-Character check misses a quote, comma, space or CRLF that joins with a
// following scalar into one Character: `"a\"\u{301}b".contains("\"")` is false.
//
// This file holds the S6 quoting suite. The vault CSV, dataset CSV and manifest
// path suites are in VaultCSVScalarTests.swift, DatasetCSVScalarTests.swift and
// ManifestPathScalarTests.swift.
//
// Every expectation here compares UTF-8 bytes, not String values: Swift's `==`
// on String is canonical equivalence, which would hide a difference between
// two spellings of the same text.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
@testable import AriaMCP

@Suite("S6 quoting is decided per Unicode scalar")
struct S6ScalarQuotingTests {

    @Test("a quote joined to a combining mark is doubled")
    func quoteBeforeCombiningMark() {
        let out = ResultComposer.s6QuoteIfNeeded("a\"\(combining)b")
        #expect(bytes(out) == bytes("\"a\"\"\(combining)b\""))
    }

    @Test("a quote joined to a variation selector is doubled")
    func quoteBeforeVariationSelector() {
        let out = ResultComposer.s6QuoteIfNeeded("a\"\(variation)b")
        #expect(bytes(out) == bytes("\"a\"\"\(variation)b\""))
    }

    @Test("the separator whose trailing space carries a combining mark still quotes")
    func separatorBeforeCombiningMark() {
        let out = ResultComposer.s6QuoteIfNeeded("x \u{00B7} \(combining)y")
        #expect(bytes(out) == bytes("\"x \u{00B7} \(combining)y\""))
    }

    @Test("CRLF is one Character but is two scalars: it quotes and renders as one escaped newline")
    func crlfQuotesAndEscapes() {
        let out = ResultComposer.s6QuoteIfNeeded("l1\r\nl2")
        #expect(bytes(out) == bytes("\"l1\\nl2\""))
    }

    @Test("a lone CR and a lone LF each render as the escaped newline")
    func loneCarriageReturnAndLineFeed() {
        #expect(bytes(ResultComposer.s6QuoteIfNeeded("a\rb")) == bytes("\"a\\nb\""))
        #expect(bytes(ResultComposer.s6QuoteIfNeeded("a\nb")) == bytes("\"a\\nb\""))
        #expect(bytes(ResultComposer.s6QuoteIfNeeded("a\r\rb")) == bytes("\"a\\n\\nb\""))
    }

    @Test("a leading space that carries a combining mark still quotes")
    func leadingSpaceBeforeCombiningMark() {
        let out = ResultComposer.s6QuoteIfNeeded(" \(combining)x")
        #expect(bytes(out) == bytes("\" \(combining)x\""))
    }

    @Test("plain quotes double, and plain text and a bare comma are untouched")
    func plainCases() {
        #expect(bytes(ResultComposer.s6QuoteIfNeeded("say \"hi\"")) == bytes("\"say \"\"hi\"\"\""))
        #expect(bytes(ResultComposer.s6QuoteIfNeeded("plain")) == bytes("plain"))
        // S6 does not quote on a comma, with or without a following mark.
        #expect(bytes(ResultComposer.s6QuoteIfNeeded("a,\(combining)b")) == bytes("a,\(combining)b"))
        #expect(bytes(ResultComposer.s6QuoteIfNeeded(" lead")) == bytes("\" lead\""))
        #expect(bytes(ResultComposer.s6QuoteIfNeeded("trail ")) == bytes("\"trail \""))
    }

    @Test("normalizeValue replaces a middle dot that carries a combining mark")
    func normalizeValueMiddleDot() {
        let out = ResultComposer.normalizeValue("a\u{00B7}\(combining)b")
        #expect(bytes(out) == bytes("a-\(combining)b"))
    }

    @Test("normalizeValue collapses a space run whose last space carries a combining mark")
    func normalizeValueSpaceRun() {
        #expect(bytes(ResultComposer.normalizeValue("a  \(combining)b")) == bytes("a \(combining)b"))
        #expect(bytes(ResultComposer.normalizeValue("a\r\nb")) == bytes("a b"))
        #expect(bytes(ResultComposer.normalizeValue("  a   b  ")) == bytes("a b"))
    }

    @Test("normalizeValue turns a CR that a combining mark follows into a space")
    func normalizeValueLoneCarriageReturnBeforeMark() {
        let out = ResultComposer.normalizeValue("a\r\(combining)b")
        #expect(bytes(out) == bytes("a \(combining)b"))
    }

    @Test("normalizeValue treats tab and NEL (U+0085) as White_Space and collapses them")
    func normalizeValueTabAndNELAreWhiteSpace() {
        let out = ResultComposer.normalizeValue("a\tb\u{85}c")
        #expect(bytes(out) == bytes("a b c"))
    }
}
