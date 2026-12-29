// TrailerSearchLinearValidationTests.swift
// Wall-clock bound on TRAILER_RE search and splitEnrichment over the long inputs
// whose outcomes Tests/ContextDistillLibTests/TrailerSearchLinearTests.swift checks.
// Each test builds its input before starting the clock and times exactly the calls
// its unit twin makes.

import Testing
@testable import ContextDistillLib

/// Measures: wall-clock time of trailerRESearch and splitEnrichment on " (*[ " x 8,000 + "x" (40,001 scalars).
/// Threshold: under 2 s (linear scans take milliseconds; the quadratic suffix/whitespace rescans took 10-23 s in Swift debug).
/// Source: the validation threshold confirmed by S-508 item 2.
@Test func trailerSearchLinearTiming_repeatedInvalidOpenings() {
    let text = String(repeating: " (*[ ", count: 8_000) + "x"
    let scalars = Array(text.unicodeScalars)
    let clock = ContinuousClock()
    let start = clock.now
    _ = trailerRESearch(scalars)
    _ = splitEnrichment(text)
    let elapsed = start.duration(to: clock.now)
    #expect(elapsed < .seconds(2), "openings took \(elapsed)")
}

/// Measures: wall-clock time of trailerRESearch and splitEnrichment on " " x 40,000 + "x" (40,001 scalars).
/// Threshold: under 2 s (linear scans take milliseconds; the quadratic suffix/whitespace rescans took 10-23 s in Swift debug).
/// Source: the validation threshold confirmed by S-508 item 2.
@Test func trailerSearchLinearTiming_longWhitespaceNonMatch() {
    let text = String(repeating: " ", count: 40_000) + "x"
    let scalars = Array(text.unicodeScalars)
    let clock = ContinuousClock()
    let start = clock.now
    _ = trailerRESearch(scalars)
    _ = splitEnrichment(text)
    let elapsed = start.duration(to: clock.now)
    #expect(elapsed < .seconds(2), "whitespace took \(elapsed)")
}

/// Measures: wall-clock time of trailerRESearch and splitEnrichment on " " x 40,000 + "x ]*)" (40,005 scalars).
/// Threshold: under 2 s (linear scans take milliseconds; the quadratic suffix/whitespace rescans took 10-23 s in Swift debug).
/// Source: the validation threshold confirmed by S-508 item 2.
@Test func trailerSearchLinearTiming_validSuffixWithoutOpening() {
    let text = String(repeating: " ", count: 40_000) + "x ]*)"
    let scalars = Array(text.unicodeScalars)
    let clock = ContinuousClock()
    let start = clock.now
    _ = trailerRESearch(scalars)
    _ = splitEnrichment(text)
    let elapsed = start.duration(to: clock.now)
    #expect(elapsed < .seconds(2), "valid suffix without opening took \(elapsed)")
}

/// Measures: wall-clock time of trailerRESearch, trailerREFinditer, finditer(pattern: "TRAILER_RE") and splitEnrichment
/// on " (*[ " x 8,000 + "x ]*)" (40,005 scalars).
/// Threshold: under 2 s (linear scans take milliseconds; the quadratic suffix/whitespace rescans took 10-23 s in Swift debug).
/// Source: the validation threshold confirmed by S-508 item 2.
@Test func trailerSearchLinearTiming_validLeftmostOpening() {
    let text = String(repeating: " (*[ ", count: 8_000) + "x ]*)"
    let scalars = Array(text.unicodeScalars)
    let clock = ContinuousClock()
    let start = clock.now
    _ = trailerRESearch(scalars)
    _ = trailerREFinditer(scalars)
    _ = finditer(pattern: "TRAILER_RE", in: scalars)
    _ = splitEnrichment(text)
    let elapsed = start.duration(to: clock.now)
    #expect(elapsed < .seconds(2), "valid leftmost trailer took \(elapsed)")
}
