@testable import PersistenceKit
import Synchronization
import Testing

struct LenientScanSkipLogCase: Sendable, CustomTestStringConvertible {
    let label: String
    let records: [(column: String, failure: String, outOfRangeTimestamp: String?)]
    let expected: String?

    var testDescription: String { label }
}

private final class CapturedSkipLines: Sendable {
    let lines = Mutex<[String]>([])
}

private let lenientScanSkipLogCases = [
    LenientScanSkipLogCase(
        label: "nothing recorded",
        records: [],
        expected: nil
    ),
    LenientScanSkipLogCase(
        label: "worked example",
        records: [
            ("filedAt", "timestamp does not parse", nil),
            ("id", "uuid does not parse", nil),
            ("filedAt", "timestamp does not parse", nil),
            ("filedAt", "timestamp is outside 0001-9999", "+58432-12-25T03:04:25.000Z"),
            ("filedAt", "timestamp is outside 0001-9999", "-00010-01-01T00:00:00.000Z"),
        ],
        expected: "lenient scan skipped 5 row(s) in table 'drawers': column 'filedAt': timestamp does not parse; column 'id': uuid does not parse; column 'filedAt': timestamp is outside 0001-9999; first out-of-range timestamp: +58432-12-25T03:04:25.000Z"
    ),
    LenientScanSkipLogCase(
        label: "nil out-of-range timestamp",
        records: [("id", "uuid does not parse", nil)],
        expected: "lenient scan skipped 1 row(s) in table 'drawers': column 'id': uuid does not parse"
    ),
]

private func recordedLog(_ row: LenientScanSkipLogCase, into capture: CapturedSkipLines) -> LenientScanSkipLog {
    var log = LenientScanSkipLog(table: "drawers") { line in capture.lines.withLock { $0.append(line) } }
    for record in row.records {
        log.record(column: record.column, failure: record.failure, outOfRangeTimestamp: record.outOfRangeTimestamp)
    }
    return log
}

struct LenientScanSkipLogTests {
    @Test(arguments: lenientScanSkipLogCases)
    func summary(_ row: LenientScanSkipLogCase) {
        let capture = CapturedSkipLines()
        #expect(recordedLog(row, into: capture).summary == row.expected)
        #expect(capture.lines.withLock { $0 } == [])
    }

    @Test(arguments: lenientScanSkipLogCases)
    func emit(_ row: LenientScanSkipLogCase) {
        let capture = CapturedSkipLines()
        recordedLog(row, into: capture).emit()
        #expect(capture.lines.withLock { $0 } == (row.expected.map { [$0] } ?? []))
    }

    @Test
    func emitDefaultSkipSummaryWritesOneLine() {
        let capture = CapturedSkipLines()
        emitDefaultSkipSummary(table: "drawers", column: "filedAt") { line in capture.lines.withLock { $0.append(line) } }
        #expect(capture.lines.withLock { $0 } == [
            "lenient scan skipped 1 row(s) in table 'drawers': column 'filedAt': value does not decode",
        ])
    }
}
