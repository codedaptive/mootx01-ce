// ScannerTests.swift
// Literal unit cases for sourceDigest, estimateTokens and splitEnrichment (twins
// of rust/src/digest.rs), and smoke tests for the PythonText helpers.
//
// The whole-bed oracle checks (digest, token estimate, trailer split and scanner
// conformance) are in
// Tests/Validation/ContextDistillLibValidationTests/ScannerValidationTests.swift.

import Testing
@testable import ContextDistillLib

// MARK: - Smoke tests for PythonText helpers

@Test("isPythonWhitespace covers the exact Python isspace() set")
func pythonWhitespaceCoverage() {
    // Use a helper to avoid Swift Testing macro UInt8 overflow on large scalar values.
    func ws(_ v: UInt32) -> Bool { isPythonWhitespace(Unicode.Scalar(v)!) }
    // Members: the full set Python 3's str.isspace() accepts. Verified with `python3 -I`
    // over every code point in 0...0x10FFFF. U+001C–U+001F are members: the oracle's
    // \s (distill_plus_converter.py) matches them, and so does str.strip().
    let members: [UInt32] = [
        0x09, 0x0A, 0x0B, 0x0C, 0x0D,                  // \t \n \v \f \r
        0x1C, 0x1D, 0x1E, 0x1F,                        // FILE, GROUP, RECORD, UNIT SEPARATOR
        0x20, 0x85, 0xA0, 0x1680,                      // SPACE, NEL, NBSP, OGHAM SPACE MARK
    ] + Array(UInt32(0x2000) ... UInt32(0x200A))       // EN QUAD through HAIR SPACE
      + [0x2028, 0x2029, 0x202F, 0x205F, 0x3000]       // LS, PS, NNBSP, MMSP, IDEOGRAPHIC SPACE
    for v in members {
        #expect(ws(v), "U+\(String(v, radix: 16, uppercase: true)) must be Python whitespace")
    }
    // Non-members: Python's isspace() is False for each of these. U+180E and U+200B
    // are format characters that look like spaces but are not whitespace to Python.
    let nonMembers: [UInt32] = [0x00, 0x1B, 0x21, 0x41, 0x7F, 0x180E, 0x200B, 0xFEFF]
    for v in nonMembers {
        #expect(!ws(v), "U+\(String(v, radix: 16, uppercase: true)) must not be Python whitespace")
    }
}

@Test("pyStrip removes U+001C and U+001F at both ends, as Python str.strip() does")
func pyStripRemovesFileSeparators() {
    // Oracle: "\x1ca\x1f".strip() == "a" (python3 -I).
    let scalars = Array("\u{1C}a\u{1F}".unicodeScalars)
    #expect(pyStrip(scalars).asString() == "a")
}

@Test("pySplit matches Python str.split() semantics")
func pySplitBehaviour() {
    let text = "  hello   world  "
    let scalars = Array(text.unicodeScalars)
    let tokens = pySplit(scalars).map { $0.asString() }
    #expect(tokens == ["hello", "world"])

    let empty = pySplit([]).map { $0.asString() }
    #expect(empty.isEmpty)

    let noWs = Array("abc".unicodeScalars)
    #expect(pySplit(noWs).count == 1)
}

@Test("estimateTokens(empty) returns 0")
func estimateTokensEmpty() {
    #expect(estimateTokens("") == 0)
}

@Test("sourceDigest hashes ASCII text")
func sourceDigestAscii() {
    #expect(sourceDigest("hello") == "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824")
}

@Test("estimateTokens estimates one word")
func estimateTokensOneWord() {
    #expect(estimateTokens("hello") == 1)
}

@Test("splitEnrichment separates a trailer")
func splitEnrichmentWithTrailer() {
    let split = splitEnrichment("Some content (*[ key: value ]*)")
    #expect(split.body == "Some content")
    #expect(split.trailer == "(*[ key: value ]*)")
}

@Test("utf8ByteOffset converts code-point index to UTF-8 byte offset")
func utf8ByteOffsetConversion() {
    // "Aé" = A (1 byte) + é (U+00E9, 2 bytes)
    let scalars = Array("Aé".unicodeScalars)
    let off0 = utf8ByteOffset(forCodePoint: 0, in: scalars)
    let off1 = utf8ByteOffset(forCodePoint: 1, in: scalars)
    let off2 = utf8ByteOffset(forCodePoint: 2, in: scalars)
    #expect(off0 == 0)
    #expect(off1 == 1)
    #expect(off2 == 3)
}
