// TrailerSearchLinearTests.swift
// Clock-free outcome checks of TRAILER_RE search and splitEnrichment on long
// inputs. The time bound is in
// Tests/Validation/ContextDistillLibValidationTests/TrailerSearchLinearValidationTests.swift.

import Testing
@testable import ContextDistillLib

@Test func trailerSearchLinear_repeatedInvalidOpenings() {
    let text = String(repeating: " (*[ ", count: 8_000) + "x"
    #expect(trailerRESearch(Array(text.unicodeScalars)) == nil)
    let split = splitEnrichment(text)
    #expect(split.body == String(text.dropFirst()))
    #expect(split.trailer == "")
}

@Test func trailerSearchLinear_longWhitespaceNonMatch() {
    let text = String(repeating: " ", count: 40_000) + "x"
    #expect(trailerRESearch(Array(text.unicodeScalars)) == nil)
    let split = splitEnrichment(text)
    #expect(split.body == "x")
    #expect(split.trailer == "")
}

@Test func trailerSearchLinear_validSuffixWithoutOpening() {
    let text = String(repeating: " ", count: 40_000) + "x ]*)"
    // A valid suffix forces the forward scan through the whitespace run, with no eligible opening.
    #expect(trailerRESearch(Array(text.unicodeScalars)) == nil)
    let split = splitEnrichment(text)
    #expect(split.body == "x ]*)")
    #expect(split.trailer == "")
}

@Test func trailerSearchLinear_validLeftmostOpening() throws {
    let text = String(repeating: " (*[ ", count: 8_000) + "x ]*)"
    let scalars = Array(text.unicodeScalars)
    let match = try #require(trailerRESearch(scalars))
    // 8,000 five-scalar openings + x + four-scalar close; the first leading
    // space starts the capture, and the final parenthesis ends it at 40,005.
    #expect(match.start == 0)
    #expect(match.end == 40_005)
    #expect(match.groups == [text])
    let iteration = trailerREFinditer(scalars)
    #expect(iteration.count == 1)
    #expect(iteration.first?.start == 0)
    #expect(iteration.first?.end == 40_005)
    #expect(iteration.first?.groups == [text])
    let dispatched = finditer(pattern: "TRAILER_RE", in: scalars)
    #expect(dispatched.count == 1)
    #expect(dispatched.first?.start == 0)
    #expect(dispatched.first?.end == 40_005)
    #expect(dispatched.first?.groups == [text])
    let split = splitEnrichment(text)
    #expect(split.body == "")
    #expect(split.trailer == String(text.dropFirst()))
}
