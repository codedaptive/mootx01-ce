// TimestampMillisecondRoundTripTests.swift
//
// A TEXT timestamp column stores what the caller's instant was, to the
// millisecond. Every instant in the shared fixture
// libs/SubstrateTypes/Tests/Conformance/epoch_millis_rounding.json is built the
// way the ARIA boundary builds it (`Date(timeIntervalSince1970: ms / 1000)`),
// written through the SQLite timestamp writer, read back through its reader,
// and narrowed with `EpochMillis.from`: the result is the fixture millisecond.
// Before 2001 a large share of those Dates sit a hair below their millisecond,
// so a writer that truncated the fraction would store the millisecond below.
//
// Scope: every fixture instant. The writer and reader are both proleptic
// Gregorian for years 0001-9999, and the fixture holds no instant past the
// writer's ceiling, 9999-12-31T23:59:59.999Z (TimestampTextEdgesTests covers
// the calendar and the clamp).

import PersistenceKit
@testable import PersistenceKitSQLite
import Foundation
import SubstrateTypes
import Testing

@Suite("TEXT timestamp keeps the caller's millisecond")
struct TimestampMillisecondRoundTripTests {

    private struct Case: Decodable { let label: String; let millis: Int64 }
    private struct Fixture: Decodable { let cases: [Case] }

    private func cases() throws -> [Case] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../../../libs/SubstrateTypes/Tests/Conformance/epoch_millis_rounding.json")
            .standardizedFileURL
        return try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url)).cases
    }

    @Test("every fixture instant writes and reads back to its millisecond")
    func writeReadBack() throws {
        let cases = try cases()
        #expect(cases.count >= 45)
        for entry in cases {
            let date = Date(timeIntervalSince1970: Double(entry.millis) / 1000)
            let text = ISO8601.string(from: date)
            let back = try #require(ISO8601.date(from: text), "\(entry.label): \(text)")
            #expect(EpochMillis.from(back) == entry.millis, "\(entry.label): \(text)")
        }
    }
}
