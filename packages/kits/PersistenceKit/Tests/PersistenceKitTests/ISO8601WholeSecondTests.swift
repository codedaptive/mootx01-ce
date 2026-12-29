// ISO8601WholeSecondTests.swift
//
// The whole-second timestamp writer `ISO8601.wholeSecondString(epochMilliseconds:)`,
// the twin of the Rust `format_iso8601_whole_seconds` (rust/src/timestamp.rs):
//
// - The literal cases of the Rust twin test: floored to the second (euclidean
//   before 1970) and clamped to the round-trip bounds (PERSISTENCEKIT_SPEC I-3).
// - Fixture Tests/Conformance/timestamp_whole_seconds.tsv, one assertion per
//   row. Its text is the exact output both ports must write.

import Foundation
import PersistenceKit
import Testing

@Suite("ISO8601 whole-second writer: floors, clamps, shared fixture")
struct ISO8601WholeSecondTests {

    /// Twin of the Rust `format_iso8601_whole_seconds_floors_and_clamps`: the literal cases, floored and clamped.
    @Test func formatIso8601WholeSecondsFloorsAndClamps() {
        #expect(ISO8601.wholeSecondString(epochMilliseconds: 0) == "1970-01-01T00:00:00Z")
        #expect(ISO8601.wholeSecondString(epochMilliseconds: 1_700_000_000_000) == "2023-11-14T22:13:20Z")
        #expect(ISO8601.wholeSecondString(epochMilliseconds: 1_700_000_000_999) == "2023-11-14T22:13:20Z")
        #expect(ISO8601.wholeSecondString(epochMilliseconds: 1_709_164_800_000) == "2024-02-29T00:00:00Z")
        #expect(ISO8601.wholeSecondString(epochMilliseconds: -1) == "1969-12-31T23:59:59Z")
        #expect(ISO8601.wholeSecondString(epochMilliseconds: -1_000) == "1969-12-31T23:59:59Z")
        #expect(ISO8601.wholeSecondString(epochMilliseconds: Int64.max) == "9999-12-31T23:59:59Z")
        #expect(ISO8601.wholeSecondString(epochMilliseconds: Int64.min) == "0001-01-01T00:00:00Z")
        #expect(
            ISO8601.date(from: ISO8601.wholeSecondString(epochMilliseconds: 1_700_000_000_123))
                == ISO8601.date(epochMilliseconds: 1_700_000_000_000)
        )
    }

    /// Every row of the shared whole-second fixture prints as its expected text.
    @Test func timestampWholeSecondsFixture() throws {
        // Same fixture path as DatasetSortOrderTests: relative to this file.
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/timestamp_whole_seconds.tsv")
            .standardizedFileURL
        let text = try String(contentsOf: url, encoding: .utf8)

        // Skip `#` comment lines and blank lines; every other line is a row.
        let rows = text.split(whereSeparator: \.isNewline).filter {
            !$0.hasPrefix("#") && !$0.allSatisfy(\.isWhitespace)
        }
        #expect(rows.count == 21, "the fixture has 21 data rows, found \(rows.count)")

        for (index, row) in rows.enumerated() {
            let columns = row.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            try #require(columns.count == 3, "row \(index): expected 3 tab-separated columns, found \(columns.count)")
            let label = columns[2]
            let millis = try #require(Int64(columns[0]), "\(label): epoch milliseconds \(columns[0]) is not an Int64")
            #expect(
                ISO8601.wholeSecondString(epochMilliseconds: millis) == columns[1],
                "\(label): \(columns[0]) ms should print as \(columns[1])"
            )
        }
    }
}
