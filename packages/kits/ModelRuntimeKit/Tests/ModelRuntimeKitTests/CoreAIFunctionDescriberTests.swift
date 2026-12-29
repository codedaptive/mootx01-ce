#if os(macOS) && canImport(CoreAI)
import CoreAI
import Testing
@testable import ModelRuntimeKitProviders

@Suite("Core AI function describer")
struct CoreAIFunctionDescriberTests {
    private struct FakeLayout: CoreAIArrayLayout {
        var shape: [Int]
        var scalarType: NDArray.ScalarType
    }

    private static let mapped: [(NDArray.ScalarType, CoreAIScalar)] = [
        (.int16, .int16),
        (.int32, .int32),
        (.float16, .float16),
        (.float32, .float32),
    ]

    @Test(arguments: NDArray.ScalarType.allCases)
    func scalarFromNDArrayScalarType(_ type: NDArray.ScalarType) {
        let expected = Self.mapped.first { $0.0 == type }?.1 ?? .other
        #expect(CoreAIScalar(type) == expected)
    }

    @Test
    func describe() {
        let layouts: [String: FakeLayout] = [
            "ids": FakeLayout(shape: [1, 512], scalarType: .int32),
            "scores": FakeLayout(shape: [1, 512, 1], scalarType: .float16),
            "unasked": FakeLayout(shape: [4], scalarType: .float32),
        ]
        let expected: [String: CoreAIValueDescription] = [
            "ids": CoreAIValueDescription(shape: [1, 512], scalar: .int32),
            "scores": CoreAIValueDescription(shape: [1, 512, 1], scalar: .float16),
            "image": CoreAIValueDescription(shape: [], scalar: .other),
        ]
        #expect(CoreAIFunctionDescriber.describe(["ids", "scores", "image"]) { layouts[$0] } == expected)
    }
}
#endif
