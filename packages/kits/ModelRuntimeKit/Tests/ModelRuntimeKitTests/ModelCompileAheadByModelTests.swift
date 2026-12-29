import Testing
@testable import ModelRuntimeKit

struct ByModelRow: Sendable, CustomTestStringConvertible {
    enum Load: Sendable { case record, nothing, denied, refusedThenGPU }
    var name: String
    var units: [ModelComputeUnit]
    var load: Load
    var outcomes: [ModelUnitCompile.Outcome]
    var loads: [ModelComputeUnit]
    var testDescription: String { name }
}

private let byModelRows: [ByModelRow] = [
    .init(name: "outcomes name the passed model", units: [.cpu], load: .record, outcomes: [.compiled], loads: [.cpu]),
    .init(name: "the caller's load runs once per unit", units: [.neuralEngine, .gpu, .cpu], load: .record,
          outcomes: [.compiled, .compiled, .compiled], loads: [.neuralEngine, .gpu, .cpu]),
    .init(name: "NothingToCompile gives nothingToCompile", units: [.cpu], load: .nothing,
          outcomes: [.nothingToCompile], loads: []),
    .init(name: "a claim refusal fails with resourceDenied", units: [.cpu], load: .denied,
          outcomes: [.failed("resourceDenied")], loads: [.cpu]),
    .init(name: "an engine refusal bars the GPU", units: [.neuralEngine, .gpu], load: .refusedThenGPU,
          outcomes: [.failed("nuextract: the Neural Engine refused it: engine said no"), .barredByEngineRefusal],
          loads: [.neuralEngine]),
]

struct ModelCompileAheadByModelTests {
    @Test("compile by model name reports one outcome per unit under that name", arguments: byModelRows)
    func compileByModelName(_ row: ByModelRow) async {
        let log = ByModelLoadLog()
        let compiles = await ModelCompileAhead.compile(model: "nuextract", units: row.units, announce: { _, _ in }) { unit in
            switch row.load {
            case .record:
                log.units.append(unit)
            case .denied:
                log.units.append(unit)
                throw RuntimeFailure.resourceDenied
            case .nothing:
                _ = try await ModelComputeLadder.load(model: "nuextract", preferring: unit, recordingIn: ModelPlacements(),
                                                      entry: { _ in .none }) { u in log.units.append(u) }
            case .refusedThenGPU:
                _ = try await ModelComputeLadder.load(model: "nuextract", preferring: unit, recordingIn: ModelPlacements(),
                                                      stoppingAt: { $0 is EngineSaidNo }, entry: { _ in .missing }) { u in
                    log.units.append(u)
                    if u == .neuralEngine { throw EngineSaidNo() }
                }
            }
        }
        #expect(compiles.map(\.model).allSatisfy { $0 == "nuextract" })
        #expect(compiles.map(\.unit) == row.units)
        #expect(compiles.map(\.outcome) == row.outcomes)
        #expect(log.units == row.loads)
    }
}
