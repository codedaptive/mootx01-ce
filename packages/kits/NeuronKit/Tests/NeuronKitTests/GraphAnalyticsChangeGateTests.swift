import Testing
@testable import NeuronKit

@Suite("GraphAnalyticsChangeGate")
struct GraphAnalyticsChangeGateTests {

    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let signatures: [String]
        let expected: [Bool]
        var testDescription: String { name }
    }

    static let rows: [Row] = [
        Row(name: "first signature admits", signatures: ["a"], expected: [true]),
        Row(name: "same signature skips", signatures: ["a", "a"], expected: [true, false]),
        Row(name: "changed signature admits", signatures: ["a", "b", "b", "a"], expected: [true, true, false, true]),
    ]

    @Test(arguments: rows)
    func admit(row: Row) async {
        let gate = GraphAnalyticsChangeGate()
        var admitted: [Bool] = []
        for signature in row.signatures {
            admitted.append(await gate.admit(signature))
        }
        #expect(admitted == row.expected)
    }
}
