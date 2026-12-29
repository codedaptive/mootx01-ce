import Testing
@testable import PersistenceKitPostgreSQL

struct PostgresSkippedCellCase: Sendable, CustomTestStringConvertible {
    let label: String
    let storedText: String
    let expectedFailure: String
    let expectedOutOfRangeTimestamp: String?

    var testDescription: String { label }
}

private let postgresSkippedCellCases = [
    PostgresSkippedCellCase(
        label: "positive infinity timestamp",
        storedText: PostgresTimestampCell.outOfRangeText(microseconds: .max),
        expectedFailure: "timestamp is outside 0001-9999",
        expectedOutOfRangeTimestamp: "postgres read failed: timestamp infinity is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"
    ),
    PostgresSkippedCellCase(
        label: "negative infinity timestamp",
        storedText: PostgresTimestampCell.outOfRangeText(microseconds: .min),
        expectedFailure: "timestamp is outside 0001-9999",
        expectedOutOfRangeTimestamp: "postgres read failed: timestamp -infinity is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"
    ),
    PostgresSkippedCellCase(
        label: "large timestamp microseconds",
        storedText: PostgresTimestampCell.outOfRangeText(microseconds: 300000000000000000),
        expectedFailure: "timestamp is outside 0001-9999",
        expectedOutOfRangeTimestamp: "postgres read failed: timestamp 300000000000000000 microseconds since 2000-01-01T00:00:00Z is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"
    ),
    PostgresSkippedCellCase(
        label: "column type mismatch",
        storedText: "postgres read failed: column type mismatch",
        expectedFailure: "postgres read failed: column type mismatch",
        expectedOutOfRangeTimestamp: nil
    ),
    PostgresSkippedCellCase(
        label: "in-range microseconds in the refusal shape",
        storedText: "postgres read failed: timestamp 5 microseconds since 2000-01-01T00:00:00Z is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z",
        expectedFailure: "postgres read failed: timestamp 5 microseconds since 2000-01-01T00:00:00Z is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z",
        expectedOutOfRangeTimestamp: nil
    ),
]

struct PostgresSkippedCellTests {
    @Test(arguments: postgresSkippedCellCases)
    func classifies(_ row: PostgresSkippedCellCase) {
        let result = postgresSkippedCell(storedText: row.storedText)
        #expect(result.failure == row.expectedFailure)
        #expect(result.outOfRangeTimestamp == row.expectedOutOfRangeTimestamp)
    }
}
