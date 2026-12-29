import Testing
import PersistenceKit
@testable import PersistenceKitSQLite

struct SQLiteSkippedCellCase: Sendable, CustomTestStringConvertible {
    let type: ColumnType?
    let storedText: String
    let expectedFailure: String
    let expectedOutOfRangeTimestamp: String?

    var testDescription: String { "\(type.map { "\($0)" } ?? "nil") \(storedText.debugDescription)" }
}

private let doesNotParse = "timestamp does not parse"
private let outOfRange = "timestamp is outside 0001-9999"

private func timestamp(_ storedText: String, outOfRange isOutOfRange: Bool) -> SQLiteSkippedCellCase {
    SQLiteSkippedCellCase(
        type: .timestamp, storedText: storedText,
        expectedFailure: isOutOfRange ? outOfRange : doesNotParse,
        expectedOutOfRangeTimestamp: isOutOfRange ? storedText : nil)
}

private let sqliteSkippedCellCases = [
    SQLiteSkippedCellCase(
        type: .uuid, storedText: "not-a-uuid",
        expectedFailure: "uuid does not parse", expectedOutOfRangeTimestamp: nil),
    timestamp("garbage", outOfRange: false),
    timestamp("2026/06/12", outOfRange: false),
    timestamp("+", outOfRange: false),
    timestamp("+58432-12-25T03:04:25.000Z", outOfRange: true),
    timestamp("-0001-01-01T00:00:00.000Z", outOfRange: true),
    timestamp("-00010-01-01T00:00:00.000Z", outOfRange: true),
    timestamp("-0000-01-01T00:00:00Z", outOfRange: true),
    timestamp("+10000-02-29T00:00:00Z", outOfRange: true),
    timestamp("+10001-02-29T00:00:00Z", outOfRange: false),
    timestamp("+2026-06-12T18:02:48.000Z", outOfRange: false),
    timestamp("+02026-06-12T18:02:48.000Z", outOfRange: false),
    timestamp("+09999-12-31T23:59:59.999Z", outOfRange: false),
    timestamp("+5 account 1234", outOfRange: false),
    timestamp("+58432-13-25T03:04:25.000Z", outOfRange: false),
    timestamp("+58432-12-25T03:04:25.000Z trailing", outOfRange: false),
    timestamp("+58432-12-25T03:04:25.000Z\u{301}", outOfRange: false),
    timestamp("+\u{661}0000-01-01T00:00:00Z", outOfRange: false),
    timestamp("+58432-12-25T03:04:25+05:30", outOfRange: true),
    timestamp("+58432-12-25T24:00:00Z", outOfRange: false),
    timestamp("+58432-12-25T03:04:25.Z", outOfRange: false),
    timestamp("+999999999999999999999-01-01T00:00:00Z", outOfRange: true),
    SQLiteSkippedCellCase(
        type: .text, storedText: "anything",
        expectedFailure: "value does not decode", expectedOutOfRangeTimestamp: nil),
    SQLiteSkippedCellCase(
        type: nil, storedText: "anything",
        expectedFailure: "value does not decode", expectedOutOfRangeTimestamp: nil),
]

struct SQLiteSkippedCellTests {
    @Test(arguments: sqliteSkippedCellCases)
    func classifies(_ row: SQLiteSkippedCellCase) {
        let result = sqliteSkippedCell(type: row.type, storedText: row.storedText)
        #expect(result.failure == row.expectedFailure)
        #expect(result.outOfRangeTimestamp == row.expectedOutOfRangeTimestamp)
    }
}
