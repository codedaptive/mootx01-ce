import Testing
@testable import ModelRuntimeKit

struct MootAIMoveDownRow: Sendable, CustomTestStringConvertible {
    let diedOn: ModelComputeUnit?
    let startUnit: ModelComputeUnit?
    let gpuFirst: Bool
    let expected: ModelComputeUnit?
    var testDescription: String {
        "(\(diedOn?.rawValue ?? "nil"), \(startUnit?.rawValue ?? "nil"), \(gpuFirst)) -> \(expected?.rawValue ?? "nil")"
    }
}

@Suite("MootAIMoveDown")
struct MootAIMoveDownTests {
    @Test("a death moves the model one unit below the unit it died on", arguments: [
        MootAIMoveDownRow(diedOn: nil, startUnit: nil, gpuFirst: false, expected: .gpu),
        MootAIMoveDownRow(diedOn: nil, startUnit: nil, gpuFirst: true, expected: .cpu),
        MootAIMoveDownRow(diedOn: nil, startUnit: .gpu, gpuFirst: false, expected: .cpu),
        MootAIMoveDownRow(diedOn: nil, startUnit: .cpu, gpuFirst: false, expected: nil),
        MootAIMoveDownRow(diedOn: .neuralEngine, startUnit: nil, gpuFirst: false, expected: .gpu),
        MootAIMoveDownRow(diedOn: .gpu, startUnit: nil, gpuFirst: false, expected: .cpu),
        MootAIMoveDownRow(diedOn: .cpu, startUnit: nil, gpuFirst: false, expected: nil),
        MootAIMoveDownRow(diedOn: .neuralEngine, startUnit: .cpu, gpuFirst: true, expected: .gpu),
    ])
    func next(_ row: MootAIMoveDownRow) {
        #expect(MootAIMoveDown.next(diedOn: row.diedOn, startUnit: row.startUnit, gpuFirst: row.gpuFirst) == row.expected)
    }

    @Test("the unit below each unit", arguments: [
        (ModelComputeUnit.neuralEngine, ModelComputeUnit?.some(.gpu)),
        (.gpu, .some(.cpu)),
        (.cpu, nil),
    ])
    func unitBelow(_ unit: ModelComputeUnit, _ expected: ModelComputeUnit?) {
        #expect(unit.unitBelow == expected)
    }
}
