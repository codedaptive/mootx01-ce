// ISO8601ParseTests.swift
//
// Pins the hand parser in `ISO8601.date(from:)` against an independent
// `ISO8601DateFormatter` reference, inside the one accept set (SPEC I-3).
//
// Why this exists: `ISO8601DateFormatter.date(from:)` is ICU-backed and
// pathologically slow at scale. The Merkle rollup re-decodes every drawer in a
// room on each insert, so during a large import this parse runs O(N²) times and
// dominated the CPU profile (~80%). `ISO8601.date(from:)` hand-parses every
// accepted shape (`YYYY-MM-DDTHH:MM:SS[.fff…]` then `Z` or `±hh:mm`) and never
// calls the formatter. These tests guarantee the parser matches the formatter
// for accepted text dated 1582-10-15 or later (same Date, millisecond
// fractions retained; digits past the millisecond floor) and returns `nil`
// for everything the formatter rejects (the corrupt-stored-value gate). Where the formatter reads text outside the accept
// set, the parser refuses it (`refusedFormsReadNilWhereTheFormatterReadsThem`).

import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite

@Suite("ISO8601 parse parity")
struct ISO8601ParseTests {

    /// Independent reference: an `ISO8601DateFormatter` pair (internet date
    /// time, with and without fractional seconds). `ISO8601` itself uses no
    /// formatter; inside the accept set, for dates from 1582-10-15 on, its
    /// parser must match this reference.
    private let refFraction: ISO8601DateFormatter = {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        return f
    }()
    private let refPlain: ISO8601DateFormatter = {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime]
        return f
    }()
    private func reference(_ s: String) -> Date? {
        refFraction.date(from: s) ?? refPlain.date(from: s)
    }

    /// Assert `ISO8601.date(from:)` agrees with the reference for `s`:
    /// both nil, or both a Date within 1µs (fractional seconds retained).
    private func assertMatches(_ s: String, _ sourceLocation: SourceLocation = #_sourceLocation) {
        let got = ISO8601.date(from: s)
        let want = reference(s)
        switch (got, want) {
        case (nil, nil):
            break
        case let (g?, w?):
            #expect(
                abs(g.timeIntervalSince1970 - w.timeIntervalSince1970) < 1e-6,
                "parse(\(s)) = \(g.timeIntervalSince1970), reference = \(w.timeIntervalSince1970)",
                sourceLocation: sourceLocation
            )
        default:
            Issue.record(
                "parse(\(s)) = \(String(describing: got)) but reference = \(String(describing: want))",
                sourceLocation: sourceLocation
            )
        }
    }

    // MARK: - Canonical forms

    @Test func canonicalWithFractionalSeconds() {
        // Millisecond and coarser fractions — the shapes this kit writes
        // (`%.3f`) — must match the reference formatter exactly.
        assertMatches("2026-06-12T18:02:48.000Z")
        assertMatches("2026-06-23T06:07:06.319Z")
        assertMatches("2026-06-23T06:07:06.1Z")
        assertMatches("2026-06-23T06:07:06.12Z")
    }

    @Test func fractionDigitsPastTheMillisecondFloor() {
        // External text can carry more than three fraction digits. They floor
        // to the millisecond, so both ports read the same instant (PERSISTENCEKIT_SPEC I-3): `.123456`
        // reads as `.123`, `.4996` as `.499`, never rounded up to `.500`.
        let whole = Date(timeIntervalSince1970: 1_782_194_826)
        for (text, millis) in [("2026-06-23T06:07:06.123456Z", 123), ("2026-06-23T06:07:06.4996Z", 499),
                               ("2026-06-23T06:07:06.0009Z", 0)] {
            let d = ISO8601.date(from: text)
            #expect(d.map { ISO8601.epochMilliseconds(from: $0) } == 1_782_194_826_000 + Int64(millis), "\(text)")
            // Within a microsecond: a `Date` resolves about an eighth of one
            // at today's dates; a sub-millisecond residue would be 0.0006 s here.
            #expect(d.map { abs($0.timeIntervalSince(whole) - Double(millis) / 1000) < 1e-6 } == true, "\(text)")
        }
    }

    @Test func longNineRunsDoNotRollIntoTheNextSecond() {
        // Digits past the millisecond floor, so a run of nines reads as `.999`
        // inside its own second (`.9995` included), never the next second.
        let whole = Date(timeIntervalSince1970: 1_782_194_826)
        for text in ["2026-06-23T06:07:06.99999999999999999Z", "2026-06-23T06:07:06.9995Z"] {
            let d = ISO8601.date(from: text)
            #expect(d.map { ISO8601.epochMilliseconds(from: $0) } == 1_782_194_826_999, "\(text)")
            #expect(d.map { $0 < whole.addingTimeInterval(1) } == true, "\(text)")
        }
    }

    @Test func canonicalWholeSeconds() {
        assertMatches("2026-06-12T18:02:48Z")
        assertMatches("2000-01-01T00:00:00Z")
        assertMatches("1999-12-31T23:59:59Z")
    }

    @Test func epochIsZero() {
        let d = ISO8601.date(from: "1970-01-01T00:00:00Z")
        #expect(d != nil)
        #expect(abs((d?.timeIntervalSince1970 ?? .nan) - 0) < 1e-9)
    }

    @Test func fractionalSecondsAreRetained() {
        // The parser keeps the millisecond fraction; it must NOT truncate to
        // whole seconds.
        let d = ISO8601.date(from: "2026-06-23T06:07:06.319Z")
        #expect(d != nil)
        let frac = (d?.timeIntervalSince1970 ?? 0).truncatingRemainder(dividingBy: 1)
        #expect(abs(frac - 0.319) < 1e-6)
    }

    @Test func leapDayValid() {
        assertMatches("2024-02-29T12:00:00Z")  // 2024 is a leap year
        assertMatches("2000-02-29T00:00:00.000Z")  // 2000 divisible by 400
    }

    // MARK: - Rejections (both the parser and the formatter return nil)

    @Test func invalidCalendarDatesRejected() {
        assertMatches("2026-13-01T00:00:00Z")  // month 13
        assertMatches("2026-00-10T00:00:00Z")  // month 0
        assertMatches("2026-06-00T00:00:00Z")  // day 0
        assertMatches("2026-06-12T18:60:00Z")  // minute 60
    }

    @Test func malformedRejected() {
        assertMatches("")
        assertMatches("not-a-date")
        assertMatches("2026-06-12")               // date only
        assertMatches("2026-06-12T18:02:48")      // no zone
        assertMatches("2026-06-12T18:02:48.Z")    // dot with no digits
    }

    // MARK: - Refused forms (nil although the formatter reads them)

    /// PERSISTENCEKIT_SPEC I-3 one accept set: `date(from:)` returns nil for each of
    /// these forms. The shared refusal fixture is
    /// `TimestampTextEdgesTests.sharedRefusalFixture`.
    @Test func refusedFormsReadNilWhereTheFormatterReadsThem() {
        let readByTheFormatter = [
            "2026-06-12T24:00:00Z",          // hour 24
            "2026-06-12T18:02:48Zxyz",       // trailing text with a lowercase z
            "2026-06-12T18:02:48ZXYZ",       // trailing text after Z
            "2026-06-12T18:02:48+0200",      // offset without a colon
            "2026-06-12T18:02:48+02",        // hour-only offset
            "2026-06-12T18:02:48+24:00",     // offset hour 24
            "1500-02-29T00:00:00Z",          // a Julian-only leap day
            "2023-02-29T12:00:00Z",          // not a leap year: the formatter rolls over to Mar 1
            "2026-06-31T00:00:00Z",          // June has 30 days: the formatter rolls over to Jul 1
            "2023-02-29T12:00:00+02:00",     // the same rollover, offset form
            "2026-06-31T00:00:00-05:00",     // the same rollover, offset form
            "2026/06/12T18:02:48Z",          // slash date separators
        ]
        for text in readByTheFormatter {
            #expect(reference(text) != nil, "the formatter reads \(text)")
            #expect(ISO8601.date(from: text) == nil, "\(text) is refused")
        }
    }

    // MARK: - Offset forms (hand-parsed, the offset applied)

    @Test func numericOffsetsMatchTheFormatter() {
        assertMatches("2026-06-12T18:02:48+05:00")
        assertMatches("2026-06-12T18:02:48-08:00")
        assertMatches("2026-06-12T18:02:48.250+00:00")
    }

    // MARK: - Round trip with string(from:)

    @Test func roundTripThroughStringFrom() {
        let samples: [TimeInterval] = [0, 1, 1_000_000, 1_765_000_000, 1_765_000_000.319, -1, 946_684_800]
        for secs in samples {
            let original = Date(timeIntervalSince1970: secs)
            let text = ISO8601.string(from: original)
            let parsed = ISO8601.date(from: text)
            #expect(parsed != nil, "round trip failed to parse \(text)")
            // string(from:) emits millisecond precision; compare to the ms.
            #expect(abs((parsed?.timeIntervalSince1970 ?? .nan) - secs) < 1e-3)
        }
    }

    // MARK: - Parity sweep (parser == formatter across many values)

    @Test func paritySweepAgainstFormatter() {
        // Format a spread of instants with the reference formatter, then assert
        // the parser reproduces them. This is the core safety guarantee.
        var t = 0.0
        for i in 0..<2000 {
            // Spread across decades, with and without fractional seconds.
            t = Double(i) * 123_457.0 + (i % 3 == 0 ? 0.137 : 0.0)
            let d = Date(timeIntervalSince1970: t)
            let withFrac = refFraction.string(from: d)
            let withoutFrac = refPlain.string(from: d)
            assertMatches(withFrac)
            assertMatches(withoutFrac)
        }
    }
}
