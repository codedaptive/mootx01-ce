// VaultCSVScalarTests.swift: vault CSV escaping, parsing and line splitting decided per Unicode scalar.
// Expectations compare UTF-8 bytes, not String values (see ScalarQuotingTests.swift).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
@testable import AriaMCP

@Suite("Vault CSV escaping and parsing are decided per Unicode scalar")
struct VaultCSVScalarTests {

    @Test("escape quotes a field with a comma that carries a combining mark")
    func escapeCommaBeforeCombiningMark() {
        let out = VaultTools.escapeCSVField("a,\(combining)b")
        #expect(bytes(out) == bytes("\"a,\(combining)b\""))
    }

    @Test("escape quotes a field with CRLF, CR or LF and leaves the bytes inside")
    func escapeLineBreaks() {
        #expect(bytes(VaultTools.escapeCSVField("l1\r\nl2")) == bytes("\"l1\r\nl2\""))
        #expect(bytes(VaultTools.escapeCSVField("a\rb")) == bytes("\"a\rb\""))
        #expect(bytes(VaultTools.escapeCSVField("a\nb")) == bytes("\"a\nb\""))
    }

    @Test("escape doubles a quote joined to a combining mark or a variation selector")
    func escapeQuoteBeforeMark() {
        #expect(bytes(VaultTools.escapeCSVField("a\"\(combining)b")) == bytes("\"a\"\"\(combining)b\""))
        #expect(bytes(VaultTools.escapeCSVField("a\"\(variation)b")) == bytes("\"a\"\"\(variation)b\""))
    }

    @Test("escape: plain quotes double and plain text is untouched")
    func escapePlain() {
        #expect(bytes(VaultTools.escapeCSVField("say \"hi\"")) == bytes("\"say \"\"hi\"\"\""))
        #expect(bytes(VaultTools.escapeCSVField("plain")) == bytes("plain"))
    }

    @Test("parse reads a doubled quote that carries a combining mark as one quote")
    func parseDoubledQuoteBeforeMark() {
        let fields = VaultTools.vaultParseCSVRecord("\"a\"\"\(combining)b\",x")
        #expect(fields.map(bytes) == [bytes("a\"\(combining)b"), bytes("x")])
        let withVariation = VaultTools.vaultParseCSVRecord("\"a\"\"\(variation)b\",x")
        #expect(withVariation.map(bytes) == [bytes("a\"\(variation)b"), bytes("x")])
    }

    @Test("parse splits at a bare comma that carries a combining mark, as Rust does")
    func parseBareCommaBeforeMark() {
        let fields = VaultTools.vaultParseCSVRecord("a,\(combining)b")
        #expect(fields.map(bytes) == [bytes("a"), bytes("\(combining)b")])
    }

    @Test("parse closes quotes at a quote that a following mark joins, as Rust does")
    func parseClosingQuoteBeforeMark() {
        let fields = VaultTools.vaultParseCSVRecord("\"a\"\(combining)")
        #expect(fields.map(bytes) == [bytes("a\(combining)")])
    }

    @Test("a quoted comma that carries a combining mark stays inside its field")
    func parseQuotedCommaBeforeMark() {
        let fields = VaultTools.vaultParseCSVRecord("\"a,\(combining)b\",y")
        #expect(fields.map(bytes) == [bytes("a,\(combining)b"), bytes("y")])
    }

    @Test("escape then parse returns each value byte for byte")
    func escapeThenParseRoundTrips() {
        let values = [
            "a\"\(combining)b", "a\"\(variation)b", "a,\(combining)b",
            "say \"hi\"", "a,b", "plain", "\"\(combining)", ",\(combining)",
        ]
        let line = values.map { VaultTools.escapeCSVField($0) }.joined(separator: ",")
        let parsed = VaultTools.vaultParseCSVRecord(line)
        #expect(parsed.map(bytes) == values.map(bytes))
    }

    @Test("the line splitter breaks at a CR that a combining mark follows")
    func splitCarriageReturnBeforeMark() {
        let lines = VaultTools.vaultSplitCSVLines("a\r\(combining)b")
        #expect(lines.map(bytes) == [bytes("a"), bytes("\(combining)b")])
    }

    @Test("the line splitter drops a line that holds only U+0085 (White_Space)")
    func splitDropsNELOnlyLine() {
        let lines = VaultTools.vaultSplitCSVLines("a\n\u{85}\nb")
        #expect(lines.map(bytes) == [bytes("a"), bytes("b")])
    }

    @Test("parse splits at a comma that a combining mark follows, and keeps the mark")
    func parseCommaThenMarkedField() {
        let fields = VaultTools.vaultParseCSVRecord("x,\(combining)y")
        #expect(fields.map(bytes) == [bytes("x"), bytes("\(combining)y")])
    }

    @Test("parse trims a leading and trailing U+0085 (White_Space) from a bare field")
    func parseLeadingNEL() {
        let fields = VaultTools.vaultParseCSVRecord("\u{85}x\u{85},y")
        #expect(fields.map(bytes) == [bytes("x"), bytes("y")])
    }
}
