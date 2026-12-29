// TimestampTextEdgesTests.swift
//
// The SQLite TEXT timestamp writer `ISO8601.string(from:)` at its edges:
//
// - Fixture Tests/Conformance/timestamp_text_edges.tsv. Every
//   instant writes exactly the fixture text and reads back to its
//   millisecond; every reader-only row (`read`: external text with digits
//   past the millisecond) reads to its millisecond, the fraction floored. The fixture covers years 1-1582 in the proleptic Gregorian
//   calendar, including 1582-10-04, 1582-10-05 and 1582-10-15 and the
//   Julian/Gregorian leap-day split at year 100 and 1500, plus the last
//   millisecond of year 9999.
// - The year-9999 clamp keeps the fraction, and the year-1 clamp floors at
//   0001-01-01T00:00:00.000Z.
// - From 1582-10-15 on, the writer prints exactly what ISO8601DateFormatter
//   printed, so no stored text changes. This is the guard on that claim: a
//   deterministic sample of instants, with sub-millisecond fractions, exact
//   half-millisecond ties and fractions just under a whole second.

import PersistenceKit
@testable import PersistenceKitSQLite
import Foundation
import SubstrateTypes
import Testing

@Suite("SQLite TEXT timestamp writer: calendar, clamp and formatter equivalence")
struct TimestampTextEdgesTests {

    /// `readOnly`: the fixture's fourth column is `read`, so the text is
    /// external input the reader must read, not text the writer prints.
    private struct Row { let millis: Int64; let text: String; let label: String; let readOnly: Bool }

    private func rows() throws -> [Row] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/timestamp_text_edges.tsv")
            .standardizedFileURL
        let text = try String(contentsOf: url, encoding: .utf8)
        return try text.split(whereSeparator: \.isNewline).compactMap { line in
            guard !line.hasPrefix("#") else { return nil }
            let f = line.split(separator: "\t").map(String.init)
            return Row(millis: try #require(Int64(f[0])), text: f[1], label: f[2],
                       readOnly: f.count > 3 && f[3] == "read")
        }
    }

    @Test("every fixture instant writes the fixture text and reads back to its millisecond")
    func sharedFixture() throws {
        let rows = try rows()
        #expect(rows.count == 22)
        #expect(rows.filter(\.readOnly).count == 2)
        for row in rows {
            if !row.readOnly {
                // Built the way callers build an instant from epoch milliseconds.
                let date = Date(timeIntervalSince1970: Double(row.millis) / 1000)
                #expect(ISO8601.string(from: date) == row.text, "\(row.label)")
            }
            let back = try #require(ISO8601.date(from: row.text), "\(row.label)")
            #expect(EpochMillis.from(back) == row.millis, "\(row.label)")
        }
    }

    @Test("the year-9999 clamp keeps the fraction; the year-1 clamp floors at its first millisecond")
    func clampBounds() {
        #expect(ISO8601.string(from: Date(timeIntervalSince1970: 253_402_300_799.999))
                == "9999-12-31T23:59:59.999Z")
        // Past the ceiling, including a value that rounds up into year 10000.
        #expect(ISO8601.string(from: Date(timeIntervalSince1970: 253_402_300_799.9997))
                == "9999-12-31T23:59:59.999Z")
        #expect(ISO8601.string(from: Date(timeIntervalSince1970: 1e15)) == "9999-12-31T23:59:59.999Z")
        #expect(ISO8601.string(from: Date(timeIntervalSince1970: -1e12)) == "0001-01-01T00:00:00.000Z")
        #expect(ISO8601.string(from: .distantPast) == "0001-01-01T00:00:00.000Z")
    }

    /// `date(epochMilliseconds:)` is the reader's `Date` for a millisecond,
    /// bit for bit, and the writer recovers the millisecond from it: on every
    /// fixture row, the clamp bounds, both sides of the epoch and a
    /// deterministic sweep of the whole range (PostgreSQL reads through it,
    /// PERSISTENCEKIT_SPEC I-3).
    @Test("the Date for an epoch millisecond is the one the text reader gives, and writes the same millisecond")
    func epochMillisecondDateIsTheReadersDate() throws {
        var millis: [Int64] = try rows().filter { !$0.readOnly }.map(\.millis)
        millis += [-62_135_596_800_000, 253_402_300_799_999, -1_001, -1_000, -999, -1, 0, 1, 999, 1_000]
        var state: UInt64 = 0x9E37_79B9_7F4A_7C15
        for _ in 0..<20_000 {
            state = state &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
            millis.append(-62_135_596_800_000 + Int64((state >> 1) % 315_537_897_600_000))
        }
        for ms in millis {
            let date = ISO8601.date(epochMilliseconds: ms)
            let text = ISO8601.string(from: date)
            let read = try #require(ISO8601.date(from: text), "\(ms)")
            #expect(date.timeIntervalSinceReferenceDate.bitPattern == read.timeIntervalSinceReferenceDate.bitPattern,
                    "\(ms) \(text)")
            #expect(ISO8601.epochMilliseconds(from: date) == ms, "\(ms) \(text)")
        }
    }

    @Test("a NaN Date writes the epoch instead of reaching the formatter")
    func nanWritesEpoch() {
        #expect(ISO8601.string(from: Date(timeIntervalSince1970: .nan)) == "1970-01-01T00:00:00.000Z")
    }

    /// Fixture Tests/Conformance/timestamp_text_refusals.tsv.
    /// Every text outside the one accept set (SPEC I-3) reads as no instant in
    /// both ports; a numeric offset `+hh:mm` still reads.
    @Test("every refusal-fixture text reads as no instant; an offset still reads")
    func sharedRefusalFixture() throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/timestamp_text_refusals.tsv")
            .standardizedFileURL
        let rows = try String(contentsOf: url, encoding: .utf8)
            .split(whereSeparator: \.isNewline)
            .filter { !$0.hasPrefix("#") }
            .map { $0.split(separator: "\t").map(String.init) }
        #expect(rows.count == 41)
        for row in rows {
            #expect(ISO8601.date(from: row[0]) == nil, "\(row[1]): \(row[0])")
        }
        let offset = try #require(ISO8601.date(from: "2026-10-05T19:22:00.500+02:00"))
        #expect(EpochMillis.from(offset) == 1_791_220_920_500)
    }

    /// Accepted forms beside the canonical `...Z`: each reads to the same epoch
    /// millisecond. Offsets are applied, a leap second before `Z`
    /// reads as the next minute's first instant, and a date before 1582-10-15
    /// with an offset reads proleptic Gregorian, as the `...Z` form does.
    @Test("the accepted offset and leap-second forms read the same instant as Rust")
    func acceptedFormsReadTheRustInstant() throws {
        let cases: [(String, Int64)] = [
            ("2026-10-05T19:22:00.500+02:00", 1_791_220_920_500),
            ("2026-10-05T15:22:00.500-02:00", 1_791_220_920_500),
            ("2026-10-05T17:22:00.500-00:00", 1_791_220_920_500),
            ("2026-10-05T17:22:00.5+00:00", 1_791_220_920_500),
            ("2026-10-05T23:59:60Z", 1_791_244_800_000),
            ("1500-03-01T02:00:00+02:00", -14_826_672_000_000),
            ("1582-10-10T00:00:00+00:00", -12_219_724_800_000),
            ("0000-01-01T00:00:00+00:00", -62_167_219_200_000),
            ("0000-01-01T00:00:00Z", -62_167_219_200_000),
            ("2026-10-05T17:22:60Z", 1_791_220_980_000),
            ("2026-10-05T17:22:00.500123Z", 1_791_220_920_500),
        ]
        for (text, millis) in cases {
            let date = try #require(ISO8601.date(from: text), "\(text) must read")
            #expect(EpochMillis.from(date) == millis, "\(text)")
        }
    }

    @Test("from 1582-10-15 on, the writer prints exactly what ISO8601DateFormatter printed")
    func formatterEquivalenceFrom1582() {
        let reference = ISO8601DateFormatter()
        reference.formatOptions = [.withInternetDateTime, .withFractionalSeconds]

        // 1582-10-15T00:00:00Z and 9999-12-31T23:59:59Z in epoch seconds.
        let low = -12_219_292_800.0
        let high = 253_402_300_799.0
        var instants: [Double] = [low, high, 0, -0.0005, 0.0005, -1, 978_307_200, 978_307_199.9995,
                                  1_000_000.5, 1_765_000_000.319, 946_684_800, -1_000_000.0015]

        // SplitMix64: deterministic across runs and platforms.
        var state: UInt64 = 0x9E37_79B9_7F4A_7C15
        func next() -> UInt64 {
            state &+= 0x9E37_79B9_7F4A_7C15
            var z = state
            z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
            z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
            return z ^ (z >> 31)
        }
        let span = UInt64(high - low)
        for i in 0..<60_000 {
            let whole = low + Double(next() % span)
            switch i % 4 {
            case 0: instants.append(whole + Double(next() % 1000) / 1000)          // whole millisecond
            case 1: instants.append(whole + Double(next() % 1_000_000) / 1_000_000) // sub-millisecond
            case 2: instants.append(whole + (Double(next() % 1000) + 0.5) / 1000)  // half-millisecond tie
            default: instants.append(whole + 0.9995 + Double(next() % 500) / 1_000_000) // just under a second
            }
        }
        // A dense band around the epoch and around 2001, where the
        // reference-date offset changes sign.
        for k in -2000...2000 {
            instants.append(Double(k) * 0.000_25)
            instants.append(978_307_200 + Double(k) * 0.000_25)
        }
        var dates = instants.map { Date(timeIntervalSince1970: $0) }

        // Dates built in reference-date space (`Date()` and
        // `Date(timeIntervalSinceReferenceDate:)`) carry Doubles the epoch
        // constructor never produces; sample them too.
        let refLow = low - 978_307_200
        let refSpan = UInt64(high - low)
        for i in 0..<20_000 {
            let whole = refLow + Double(next() % refSpan)
            let fraction = i % 2 == 0 ? Double(next() % 1_000_000) / 1_000_000
                                      : (Double(next() % 1000) + 0.5) / 1000
            dates.append(Date(timeIntervalSinceReferenceDate: whole + fraction))
        }

        var mismatches: [String] = []
        for date in dates {
            let secs = date.timeIntervalSince1970
            let ours = ISO8601.string(from: date)
            let theirs = reference.string(from: date)
            if ours != theirs, mismatches.count < 10 {
                mismatches.append("\(secs): writer \(ours), formatter \(theirs)")
            }
        }
        #expect(mismatches.isEmpty, "\(mismatches)")
    }
}
