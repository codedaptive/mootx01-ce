import Testing
@testable import ModelRuntimeKit

@Suite("Model process policy start unit")
struct ModelProcessPolicyStartUnitTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let preferring: ModelComputeUnit
        let startUnit: ModelComputeUnit?
        let expected: ModelComputeUnit
        var testDescription: String { "(\(preferring.rawValue), \(startUnit?.rawValue ?? "nil")) -> \(expected.rawValue)" }
    }

    @Test("the start is the lower of the preferred unit and the start unit", arguments: [
        Row(preferring: .neuralEngine, startUnit: nil, expected: .neuralEngine),
        Row(preferring: .neuralEngine, startUnit: .gpu, expected: .gpu),
        Row(preferring: .neuralEngine, startUnit: .cpu, expected: .cpu),
        Row(preferring: .gpu, startUnit: .neuralEngine, expected: .gpu),
        Row(preferring: .cpu, startUnit: .gpu, expected: .cpu),
        Row(preferring: .gpu, startUnit: .cpu, expected: .cpu),
    ])
    func startingUnit(_ row: Row) {
        #expect(ModelProcessPolicy.startingUnit(preferring: row.preferring, startUnit: row.startUnit) == row.expected)
    }
}
