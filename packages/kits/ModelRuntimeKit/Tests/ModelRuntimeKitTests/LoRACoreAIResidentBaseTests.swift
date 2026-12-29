#if os(macOS) && canImport(CoreAI)
import CoreAI
import ModelRuntimeKit
import Testing
@testable import ModelRuntimeKitProviders

@Suite("LoRA Core AI resident base")
struct LoRACoreAIResidentBaseTests {
    struct FakeLayout: CoreAIArrayLayout, Sendable {
        let shape: [Int]
        let scalarType: NDArray.ScalarType
    }

    @Test func freshStates() throws {
        let layout = try ResidentStepLayout(names: ["cache_k", "cache_v"], shape: [2, 1, 2, 8, 4],
                                        elementType: "float16", extendChunkLength: nil)
        let states = try CoreAIResidentBase.freshStates(layout: layout)
        #expect(states.keys.sorted() == ["cache_k", "cache_v"])
        for array in states.values {
            #expect(array.shape == [2, 1, 2, 8, 4])
            #expect(array.scalarType == .float16)
            guard let elements = array.view(as: Float16.self).contiguousElements else {
                Issue.record("fresh state is not contiguous")
                continue
            }
            let count = elements.count
            var nonZero = 0
            for index in 0..<count where elements[index] != 0 { nonZero += 1 }
            #expect(count == 128)
            #expect(nonZero == 0)
        }
    }

    @Test(arguments: [
        (FakeLayout(shape: [2, 1], scalarType: .float16), LoRAGraphInput(name: "b", shape: [2, 1], isFloat16: true)),
        (FakeLayout(shape: [-1, 3], scalarType: .float32), LoRAGraphInput(name: "a", shape: [-1, 3], isFloat16: false)),
    ])
    func graphInput(_ layout: FakeLayout, _ expected: LoRAGraphInput) {
        #expect(CoreAIResidentBase.graphInput(name: expected.name, layout: layout) == expected)
    }
}
#endif
