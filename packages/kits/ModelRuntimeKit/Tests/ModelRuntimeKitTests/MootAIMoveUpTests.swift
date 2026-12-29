import Testing
@testable import ModelRuntimeKit

@Suite("MootAIMoveUp")
struct MootAIMoveUpTests {
    @Test("move-up respects the requested ceiling", arguments: [
        (ModelComputeUnit.neuralEngine, ModelComputeUnit?.none, false, true, ModelComputeUnit?.none),
        (.neuralEngine, nil, true, false, nil),
        (.gpu, nil, false, true, .some(.gpu)),
        (.neuralEngine, .some(.gpu), false, false, .some(.gpu)),
        (.gpu, .some(.gpu), false, true, .some(.gpu)),
        (.cpu, .some(.gpu), false, true, .some(.cpu)),
        (.gpu, .some(.cpu), false, false, .some(.cpu)),
        (.neuralEngine, .some(.cpu), false, false, .some(.cpu)),
        (.cpu, .some(.cpu), false, true, .some(.cpu)),
        (.gpu, .some(.gpu), true, true, .some(.gpu)),
    ])
    func restart(_ unit: ModelComputeUnit, _ requested: ModelComputeUnit?, _ gpuFirst: Bool,
                 _ expectedRestart: Bool, _ expectedUnit: ModelComputeUnit?) {
        let result = MootAIMoveUp.restart(movingUpTo: unit, requested: requested, gpuFirst: gpuFirst)
        #expect(result.restart == expectedRestart)
        #expect(result.startUnit == expectedUnit)
    }
}
