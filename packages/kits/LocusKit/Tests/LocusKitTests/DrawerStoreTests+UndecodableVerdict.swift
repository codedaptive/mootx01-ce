import Testing
@testable import LocusKit

extension DrawerStoreTests {
    struct Case: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let skipped: Int
        let first: Result<Drawer, any Error>?
        let expected: Result<Bool?, LocusKitError>
    }

    static let cases: [Case] = [
        Case(testDescription: "skipped by storage", skipped: 1, first: nil, expected: .success(true)),
        Case(testDescription: "no row", skipped: 0, first: nil, expected: .success(nil)),
        Case(testDescription: "decodes", skipped: 0, first: .success(LocusKitTests.sampleDrawer(id: "d1")),
             expected: .success(false)),
        Case(testDescription: "corrupt value", skipped: 0,
             first: .failure(LocusKitError.corruptStoredValue(
                 table: "drawers", column: "lineageID", storedText: "not-a-uuid")),
             expected: .success(true)),
        Case(testDescription: "other decode error", skipped: 0,
             first: .failure(LocusKitError.invalidContent("unreadable")),
             expected: .failure(.invalidContent("unreadable"))),
    ]

    @Test(arguments: DrawerStoreTests.cases)
    func undecodableVerdictFlagsOnlyCorruption(_ row: Case) throws {
        switch row.expected {
        case .success(let expected):
            #expect(try DrawerStore.undecodableVerdict(skipped: row.skipped, first: row.first) == expected)
        case .failure(let error):
            #expect(throws: error) {
                _ = try DrawerStore.undecodableVerdict(skipped: row.skipped, first: row.first)
            }
        }
    }
}
