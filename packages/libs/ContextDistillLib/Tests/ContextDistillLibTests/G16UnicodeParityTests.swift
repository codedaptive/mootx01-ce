// G-16 oracle parity: Unicode classes, casefolding and whitespace sections. Helpers: TestSupport+G16*.swift.

import Foundation
import Testing
@testable import ContextDistillLib

@Test("G-16 regex_word_class")
func g16RegexWordClass() throws {
    // Exhaustive over every Unicode scalar in both membership directions; a sample cannot establish the frozen class.
    try g16RegexClass("regex_word_class", predicate: isPythonWordChar)
}

// Exhaustive over every Unicode scalar in both membership directions; a sample cannot establish the frozen class.
@Test("G-16 regex_digit_class")
func g16RegexDigitClass() throws {
    try g16RegexClass("regex_digit_class", predicate: pyIsDigit)
}

// MARK: - Unicode digits in intent scanners

@Test("G-16 scanner_unicode_digits")
func g16ScannerUnicodeDigits() throws {
    let section = "scanner_unicode_digits"
    let cases = try g16Cases(section)
    #expect(!cases.isEmpty)
    for row in cases {
        let input = try #require(row["input"] as? [String: String])
        let pattern = try #require(input["pattern"])
        let text = try #require(input["text"])
        let expected = try #require(row["expected"] as? [[String: Any]])
        let scalars = Array(text.unicodeScalars)
        let actual: [[String: Any]] = finditer(pattern: pattern, in: scalars).map { match in
            // G-10: Swift already exposes captures only; the full match is its source slice.
            ["start": match.start, "end": match.end,
             "text": g16Slice(scalars, match.start, match.end),
             "groups": match.groups.map { $0.map { $0 as Any } ?? NSNull() }]
        }
        g16Check(section, g16Name(row), actual: actual, expected: expected)
    }
}

@Test("G-16 py_whitespace_tokens")
func g16PyWhitespaceTokens() throws {
    // No oracle: expected values are Python str semantics (isspace, strip).
    // The spans are maximal runs of scalars for which isPythonWhitespace is false.
    // The same runs also drive LLMLinguaSelection's whitespace-gap check at rate 1.
    let section = "py_whitespace_tokens"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String,
              let expected = c["expected"] as? [String: Any],
              let expectedSpans = expected["spans"],
              let expectedStripped = expected["stripped"] else {
            g16Malformed(section, name)
            continue
        }
        let scalars = Array(input.unicodeScalars)
        var byteOffsets = [0]
        for s in scalars {
            byteOffsets.append(byteOffsets[byteOffsets.count - 1] + s.utf8.count)
        }

        var spans: [[String: Any]] = []
        var words: [LLMLinguaWordScore] = []
        var i = 0
        while i < scalars.count {
            if isPythonWhitespace(scalars[i]) {
                i += 1
                continue
            }
            var j = i
            while j < scalars.count, !isPythonWhitespace(scalars[j]) {
                j += 1
            }
            let text = g16String(scalars[i..<j])
            spans.append(["start": i, "end": j, "text": text])
            words.append(LLMLinguaWordScore(
                span: EvidenceSpan(startScalar: i, endScalar: j,
                                   startUTF8Byte: byteOffsets[i], endUTF8Byte: byteOffsets[j]),
                text: text, keepScore: 1, chunkIndex: 0, budgetTokenCount: 1))
            i = j
        }
        g16Check(section, name, actual: spans, expected: expectedSpans)
        g16Check(section, name, actual: g16String(pyStrip(scalars)), expected: expectedStripped)

        // The gaps between these words are Python whitespace, so the gap check
        // must accept them and, at rate 1, return the source unchanged.
        do {
            let result = LLMLinguaScoreResult(
                packageID: "g16-oracle-parity", tokenizerID: "g16-oracle-parity",
                family: .wordPiece, words: words)
            let projection = try LLMLinguaSelection.project(result, source: input, rate: 1)
            g16Check(section, name, actual: projection.text, expected: input)
        } catch {
            Issue.record("G-16 \(section) case \(name): LLMLinguaSelection.project rejected Python-whitespace gaps: \(error)")
        }
    }
}

@Test("G-16 casefold_table")
func g16CasefoldTable() throws {
    try checkCasefoldTable()
}

@Test("G-16 ignorecase_pairs")
func g16IgnoreCasePairs() throws {
    try checkIgnoreCasePairs()
}
