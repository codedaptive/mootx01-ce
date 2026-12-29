// DatasetCSVScalarTests.swift: dataset CSV parsing and text rendering decided per Unicode scalar.
// Expectations compare UTF-8 bytes, not String values (see ScalarQuotingTests.swift).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
@testable import AriaMCP

@Suite("Dataset CSV parsing and text rendering are decided per Unicode scalar")
struct DatasetCSVScalarTests {

    @Test("parse reads a doubled quote that carries a combining mark as one quote")
    func parseDoubledQuoteBeforeMark() {
        let fields = DatasetTools.parseCSVRecord("\"a\"\"\(combining)b\",x")
        #expect(fields.map(bytes) == [bytes("a\"\(combining)b"), bytes("x")])
        let withVariation = DatasetTools.parseCSVRecord("\"a\"\"\(variation)b\",x")
        #expect(withVariation.map(bytes) == [bytes("a\"\(variation)b"), bytes("x")])
    }

    @Test("parse splits at a bare comma that carries a combining mark, as Rust does")
    func parseBareCommaBeforeMark() {
        let fields = DatasetTools.parseCSVRecord("a,\(combining)b")
        #expect(fields.map(bytes) == [bytes("a"), bytes("\(combining)b")])
    }

    @Test("parse closes quotes at a quote that a following mark joins, as Rust does")
    func parseClosingQuoteBeforeMark() {
        let fields = DatasetTools.parseCSVRecord("\"a\"\(combining)")
        #expect(fields.map(bytes) == [bytes("a\(combining)")])
    }

    @Test("a quoted comma that carries a combining mark stays inside its field")
    func parseQuotedCommaBeforeMark() {
        let fields = DatasetTools.parseCSVRecord("\"a,\(combining)b\",y")
        #expect(fields.map(bytes) == [bytes("a,\(combining)b"), bytes("y")])
    }

    @Test("text values escape a quote and a backslash that a following mark joins")
    func typedTextEscapesPerScalar() {
        let quote = DatasetTools.typedValueToString(.text("a\"\(combining)b"))
        #expect(bytes(quote) == bytes("\"a\\\"\(combining)b\""))
        let variationQuote = DatasetTools.typedValueToString(.text("a\"\(variation)b"))
        #expect(bytes(variationQuote) == bytes("\"a\\\"\(variation)b\""))
        let backslash = DatasetTools.typedValueToString(.text("a\\\(combining)b"))
        #expect(bytes(backslash) == bytes("\"a\\\\\(combining)b\""))
        let plain = DatasetTools.typedValueToString(.text("say \"hi\" \\"))
        #expect(bytes(plain) == bytes("\"say \\\"hi\\\" \\\\\""))
    }

    @Test("the line splitter breaks at a CR that a combining mark follows")
    func splitCarriageReturnBeforeMark() {
        let lines = DatasetTools.splitCSVLines("a\r\(combining)b")
        #expect(lines.map(bytes) == [bytes("a"), bytes("\(combining)b")])
    }

    @Test("the line splitter drops a line that holds only U+0085 (White_Space)")
    func splitDropsNELOnlyLine() {
        let lines = DatasetTools.splitCSVLines("a\n\u{85}\nb")
        #expect(lines.map(bytes) == [bytes("a"), bytes("b")])
    }

    @Test("parse splits at a comma that a combining mark follows, and keeps the mark")
    func parseCommaThenMarkedField() {
        let fields = DatasetTools.parseCSVRecord("x,\(combining)y")
        #expect(fields.map(bytes) == [bytes("x"), bytes("\(combining)y")])
    }

    @Test("parse trims a leading and trailing U+0085 (White_Space) from a bare field")
    func parseLeadingNEL() {
        let fields = DatasetTools.parseCSVRecord("\u{85}x\u{85},y")
        #expect(fields.map(bytes) == [bytes("x"), bytes("y")])
    }
}
