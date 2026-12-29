// ISO8601FormatterTests.swift
//
// Verifies that the ISO8601 enum (PersistenceKit core, ISO8601.swift) produces correct
// internet date-time format with fractional seconds, that round-trips
// preserve the date within millisecond precision, and that the writer
// stays cheap: 10_000 calls under 500ms of calling-thread CPU time. The writer
// prints the text by hand (proleptic Gregorian, see TimestampTextEdgesTests);
// the gate is intended to catch per-call ICU formatter instantiation without
// counting time spent descheduled under machine load.

import PersistenceKit
@testable import PersistenceKitSQLite
import Testing
import Foundation
import Darwin

@Suite("ISO8601 formatter — correctness and performance")
struct ISO8601FormatterTests {

    // Spot-checks the output format: internet date-time with fractional seconds
    // (as required by .withInternetDateTime + .withFractionalSeconds).
    @Test("string(from:) produces internet date-time with fractional seconds")
    func formatProducesInternetDateTimeFormat() {
        let epoch = Date(timeIntervalSince1970: 0)
        let s = ISO8601.string(from: epoch)
        // Must contain the date-time separator.
        #expect(s.contains("T"), "expected T separator in '\(s)'")
        // Must contain a UTC marker or numeric offset.
        #expect(s.hasSuffix("Z") || s.contains("+") || (s.dropFirst(20).contains("-")),
                "expected UTC marker in '\(s)'")
        // Fractional seconds present.
        #expect(s.contains("."), "expected fractional seconds in '\(s)'")
        // Minimum plausible length for a full internet date-time: "1970-01-01T00:00:00.000Z" = 24 chars.
        #expect(s.count >= 24, "date string '\(s)' is too short")
    }

    // A known epoch value encodes and decodes symmetrically.
    @Test("round-trip preserves date within millisecond precision")
    func roundTripPreservesDate() {
        // 1_000_000.5s since epoch: non-trivial value with fractional seconds.
        let original = Date(timeIntervalSince1970: 1_000_000.5)
        let encoded = ISO8601.string(from: original)
        let decoded = ISO8601.date(from: encoded)
        #expect(decoded != nil, "ISO8601.date(from:) must parse a string it produced")
        if let d = decoded {
            let diff = abs(d.timeIntervalSince1970 - original.timeIntervalSince1970)
            // Fractional seconds are stored to millisecond precision.
            #expect(diff < 0.001, "round-trip error \(diff)s exceeds 1ms tolerance")
        }
    }

    // Malformed input must not crash; it must return nil.
    @Test("date(from:) returns nil for invalid input")
    func dateFromInvalidStringReturnsNil() {
        #expect(ISO8601.date(from: "not-a-date") == nil)
        #expect(ISO8601.date(from: "") == nil)
        #expect(ISO8601.date(from: "2026-99-99") == nil)
    }

    // Multiple distinct dates encode to distinct strings (no aliasing).
    @Test("distinct dates produce distinct strings")
    func distinctDatesProduceDistinctStrings() {
        let a = ISO8601.string(from: Date(timeIntervalSince1970: 1_000))
        let b = ISO8601.string(from: Date(timeIntervalSince1970: 2_000))
        let c = ISO8601.string(from: Date(timeIntervalSince1970: 1_000))
        #expect(a != b, "different dates must produce different strings")
        #expect(a == c, "same date must produce the same string")
    }

    // The 500ms CPU ceiling is intended to catch per-call formatter creation
    // without counting time descheduled under machine load. No awaits occur
    // between clock reads, so both readings measure the same calling thread.
    @Test("10_000 calls to string(from:) use under 500ms of thread CPU time (cost gate)")
    func writerCostGate() throws {
        let date = Date(timeIntervalSince1970: 1_000_000.0)
        var start = timespec()
        try #require(clock_gettime(CLOCK_THREAD_CPUTIME_ID, &start) == 0,
                     "the calling thread's CPU clock must be available")
        for _ in 0..<10_000 {
            _ = ISO8601.string(from: date)
        }
        var end = timespec()
        try #require(clock_gettime(CLOCK_THREAD_CPUTIME_ID, &end) == 0,
                     "the calling thread's CPU clock must be available")
        let elapsed = Double(end.tv_sec - start.tv_sec)
            + Double(end.tv_nsec - start.tv_nsec) / 1_000_000_000
        #expect(elapsed < 0.5,
                "10_000 calls used \(String(format: "%.3f", elapsed)) CPU seconds — expected < 0.500s; avoid per-call formatter creation.")
    }
}
