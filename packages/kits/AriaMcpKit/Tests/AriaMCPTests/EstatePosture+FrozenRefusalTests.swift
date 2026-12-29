import Testing
@testable import AriaMCP

@Suite("EstatePosture frozen refusal")
struct EstatePostureFrozenRefusalTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let posture: EstatePosture
        let tool: String
        let expected: AriaV2OperationalRefusal?
        var testDescription: String { "\(posture.rawValue) \(tool)" }
    }

    static let rows: [Row] = [
        Row(posture: .frozen, tool: "moot_erase_memory", expected: AriaV2OperationalRefusal(
            code: "estate_frozen",
            message: "estate is frozen (serve --frozen): moot_erase_memory is a mutating tool and was refused",
            retryable: false)),
        Row(posture: .frozen, tool: "moot_memory_search", expected: nil),
        Row(posture: .live, tool: "moot_erase_memory", expected: nil),
    ]

    @Test(arguments: rows)
    func frozenRefusal(_ row: Row) {
        #expect(row.posture.frozenRefusal(tool: row.tool) == row.expected)
    }
}
