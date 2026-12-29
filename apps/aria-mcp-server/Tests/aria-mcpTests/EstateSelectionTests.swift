import Testing
import GeniusLocusKit
@testable import aria_mcp

@Suite("aria-mcp estate selection")
struct EstateSelectionTests {
    struct OpeningRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let kind: EstateRecordKind
        let inMemory: Bool
        let registered: Bool
    }

    static let openingRows: [OpeningRow] = [
        OpeningRow(testDescription: "registered, not in memory", kind: .registered, inMemory: false, registered: true),
        OpeningRow(testDescription: "registered, in memory", kind: .registered, inMemory: true, registered: false),
        OpeningRow(testDescription: "transient, not in memory", kind: .transient, inMemory: false, registered: false),
        OpeningRow(testDescription: "transient, in memory", kind: .transient, inMemory: true, registered: false),
    ]

    @Test(arguments: openingRows)
    func isRegisteredOpeningByKindAndInMemory(row: OpeningRow) {
        #expect(AriaMCPMain.isRegisteredOpening(kind: row.kind, inMemory: row.inMemory) == row.registered)
    }
}
