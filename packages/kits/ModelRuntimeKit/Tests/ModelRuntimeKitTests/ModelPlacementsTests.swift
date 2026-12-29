import Testing
@testable import ModelRuntimeKit

@Suite("Model placements")
struct ModelPlacementsTests {
    @Test("latest placements are sorted by model and requested lane")
    func record() {
        let placements = ModelPlacements()
        let aGPU = ModelPlacement(model: "a", requestedUnit: .gpu, unit: .gpu, fallbackReason: nil)
        let aCPU = ModelPlacement(model: "a", requestedUnit: .cpu, unit: .cpu, fallbackReason: nil)
        let aPreferred = ModelPlacement(model: "a", requestedUnit: .neuralEngine, unit: .neuralEngine, fallbackReason: nil)
        let replacement = ModelPlacement(model: "a", requestedUnit: .gpu, unit: .cpu, fallbackReason: "refused")
        let b = ModelPlacement(model: "b", requestedUnit: .neuralEngine, unit: .gpu, fallbackReason: "refused")
        placements.record(b)
        placements.record(aCPU, startUnit: .cpu)
        placements.record(aGPU, startUnit: .gpu)
        placements.record(aPreferred)
        placements.record(replacement, startUnit: .gpu)
        #expect(placements.all() == [aPreferred, replacement, aCPU, b])
    }
}
