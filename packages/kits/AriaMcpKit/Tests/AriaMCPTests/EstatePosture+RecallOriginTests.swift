import GeniusLocusKit
import Testing
@testable import AriaMCP

@Suite("EstatePosture recall origin")
struct EstatePostureRecallOriginTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let posture: EstatePosture
        let expected: RecallOrigin
        var testDescription: String { posture.rawValue }
    }

    static let rows: [Row] = [
        Row(posture: .frozen, expected: .internal),
        Row(posture: .live, expected: .external),
    ]

    @Test(arguments: rows)
    func recallOrigin(_ row: Row) {
        #expect(row.posture.recallOrigin == row.expected)
    }
}
