// codechi:test zut
import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

@Suite("DrawerStore drawer date cell decode")
struct DrawerFromRowDateDecodeTests {
    enum Expected: Equatable, Sendable {
        case milliseconds(Int64)
        case corrupt(String)
    }

    struct Case: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let cell: TypedValue?
        let filedAt: Expected
        let eventTime: Expected
    }

    static let cases: [Case] = [
        Case(testDescription: "timestamp", cell: .timestamp(Date(timeIntervalSince1970: 1_700_000_000.123)),
             filedAt: .milliseconds(1_700_000_000_123), eventTime: .milliseconds(1_700_000_000_123)),
        Case(testDescription: "int ms", cell: .int(1_700_000_000_123),
             filedAt: .milliseconds(1_700_000_000_123), eventTime: .milliseconds(1_700_000_000_123)),
        Case(testDescription: "iso text", cell: .text("2023-11-14T22:13:20.123Z"),
             filedAt: .milliseconds(1_700_000_000_123), eventTime: .milliseconds(1_700_000_000_123)),
        Case(testDescription: "empty text", cell: .text(""), filedAt: .milliseconds(0), eventTime: .corrupt("")),
        Case(testDescription: "non-ISO text", cell: .text("NOT-A-DATE"),
             filedAt: .corrupt("NOT-A-DATE"), eventTime: .corrupt("NOT-A-DATE")),
        Case(testDescription: "null", cell: .null, filedAt: .milliseconds(0), eventTime: .corrupt("")),
        Case(testDescription: "absent", cell: nil, filedAt: .milliseconds(0), eventTime: .corrupt("")),
    ]

    struct OptionalDateCase: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let cell: TypedValue?
        let expected: Int64?
    }

    static let optionalDateCases: [OptionalDateCase] = [
        OptionalDateCase(testDescription: "timestamp", cell: .timestamp(Date(timeIntervalSince1970: 1_700_000_000.123)), expected: 1_700_000_000_123),
        OptionalDateCase(testDescription: "iso text", cell: .text("2023-11-14T22:13:20.123Z"), expected: 1_700_000_000_123),
        OptionalDateCase(testDescription: "empty text", cell: .text(""), expected: nil),
        OptionalDateCase(testDescription: "non-ISO text", cell: .text("NOT-A-DATE"), expected: nil),
        OptionalDateCase(testDescription: "null", cell: .null, expected: nil),
        OptionalDateCase(testDescription: "absent", cell: nil, expected: nil),
    ]

    @Test(arguments: DrawerFromRowDateDecodeTests.optionalDateCases, ["tombstonedAt", "subject_at"])
    func drawerOptionalDateCellDecode(_ row: OptionalDateCase, _ column: String) throws {
        var values: [String: TypedValue] = [
            "id": .text("drawer-date-test"),
            "filedAt": .timestamp(Date(timeIntervalSince1970: 1_700_000_000.123)),
            "eventTime": .timestamp(Date(timeIntervalSince1970: 1_700_000_000.123)),
        ]
        values[column] = row.cell
        let drawer = try DrawerStore.drawerFromRow(StorageRow(values: values))
        let date = column == "tombstonedAt" ? drawer.tombstonedAt : drawer.subjectAt
        #expect(date.map { ($0.timeIntervalSince1970 * 1_000).rounded() } == row.expected.map(Double.init))
    }

    @Test(arguments: DrawerFromRowDateDecodeTests.cases, ["filedAt", "eventTime"])
    func drawerDateCellDecode(_ row: Case, _ column: String) throws {
        let otherColumn = column == "filedAt" ? "eventTime" : "filedAt"
        var values: [String: TypedValue] = [
            "id": .text("drawer-date-test"),
            otherColumn: .timestamp(Date(timeIntervalSince1970: 1_700_000_000.123)),
        ]
        values[column] = row.cell
        let storageRow = StorageRow(values: values)

        switch column == "filedAt" ? row.filedAt : row.eventTime {
        case .milliseconds(let expected):
            let drawer = try DrawerStore.drawerFromRow(storageRow)
            let date = column == "filedAt" ? drawer.filedAt : drawer.eventTime
            #expect((date.timeIntervalSince1970 * 1_000).rounded() == Double(expected))
        case .corrupt(let storedText):
            #expect(throws: LocusKitError.corruptStoredValue(
                table: "drawers", column: column, storedText: storedText
            )) {
                _ = try DrawerStore.drawerFromRow(storageRow)
            }
        }
    }
}
