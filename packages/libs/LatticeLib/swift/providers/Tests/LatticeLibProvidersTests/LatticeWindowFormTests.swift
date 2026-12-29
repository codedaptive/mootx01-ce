import ModelRuntimeKit
import ModelRuntimeKitProviders
import Testing
@testable import LatticeLibProviders
#if os(macOS) && canImport(CoreAI)
import CoreAI
#endif

@Suite struct LatticeWindowFormTests {
    static let shape = LatticeClassifierShape(labelCapacity: 2, sequenceLength: 8, temperature: 1, classTokenPooling: .average)
    static let f16 = CoreAIValueDescription(shape: [1, 8], scalar: .float16)
    static let other = CoreAIValueDescription(shape: [1, 8], scalar: .other)
    static let pool16 = CoreAIValueDescription(shape: [1, 2, 8], scalar: .float16)
    static let hiLoSet = ["input_hi": f16, "input_lo": f16, "attention_mask": f16, "segment_ids": f16, "label_pool": pool16]
    static let idsSet = ["input_ids": other, "attention_mask": other, "segment_ids": other,
                         "label_pool": CoreAIValueDescription(shape: [1, 2, 8], scalar: .other)]
    static let out16 = ["logits": CoreAIValueDescription(shape: [2], scalar: .float16)]

    @Test(arguments: [
        (hiLoSet, out16, LatticeWindowForm.float16HiLo),
        (["input_hi": f16, "attention_mask": f16, "segment_ids": f16, "label_pool": pool16], out16, nil),
        (hiLoSet.merging(["input_ids": f16]) { $1 }, out16, nil),
        (hiLoSet.merging(["segment_ids": other]) { $1 }, out16, nil),
        (hiLoSet.merging(["input_lo": CoreAIValueDescription(shape: [8], scalar: .float16)]) { $1 }, out16, nil),
        (hiLoSet.merging(["label_pool": CoreAIValueDescription(shape: [1, 2, 8], scalar: .other)]) { $1 }, out16, nil),
        (hiLoSet.merging(["label_pool": CoreAIValueDescription(shape: [2, 8], scalar: .float16)]) { $1 }, out16, nil),
        (idsSet, ["logits": CoreAIValueDescription(shape: [1, 2], scalar: .other)], nil),
        ([:], out16, nil),
        (hiLoSet, ["logits": CoreAIValueDescription(shape: [2], scalar: .other)], nil),
        (hiLoSet, ["logits": CoreAIValueDescription(shape: [3], scalar: .float16)], nil),
        (hiLoSet, ["logits": CoreAIValueDescription(shape: [1, 2], scalar: .float16)], nil),
        (hiLoSet, out16.merging(["hidden": CoreAIValueDescription(shape: [2], scalar: .float16)]) { $1 }, nil),
        (hiLoSet, [:], nil),
    ] as [([String: CoreAIValueDescription], [String: CoreAIValueDescription], LatticeWindowForm?)])
    func form(inputs: [String: CoreAIValueDescription], outputs: [String: CoreAIValueDescription],
              expected: LatticeWindowForm?) throws {
        guard let expected else {
            #expect(throws: RuntimeFailure.assetMismatch) { try LatticeWindowForm(inputs: inputs, outputs: outputs, shape: Self.shape) }
            return
        }
        #expect(try LatticeWindowForm(inputs: inputs, outputs: outputs, shape: Self.shape) == expected)
    }

    #if os(macOS) && canImport(CoreAI)
    typealias Read = LatticeProvidersTestSupport.ArrayRead
    static let ids: [Int32] = [50_281, 50_368, 512, 50_368, 2_047, 50_282, 2_048]
    static let mask: [Double] = [1, 1, 1, 1, 1, 1, 1, 0]
    static let segments: [Double] = [0, 0, 0, 0, 0, 1, 1, 1]
    static let pool: [Double] = [0, 0.5, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0.5, 0, 0, 0]
    @Test(arguments: [
        (ids, [
            "input_hi": Read(scalar: .float16, shape: [1, 8], values: [196, 196, 2, 196, 7, 196, 8, 196]),
            "input_lo": Read(scalar: .float16, shape: [1, 8], values: [105, 192, 0, 192, 255, 106, 0, 107]),
            "attention_mask": Read(scalar: .float16, shape: [1, 8], values: mask),
            "segment_ids": Read(scalar: .float16, shape: [1, 8], values: segments),
            "label_pool": Read(scalar: .float16, shape: [1, 2, 8], values: pool)]),
        ([600_000, 1, 2, 3, 4, 5], nil),
    ] as [([Int32], [String: Read]?)])
    func graphInputs(ids: [Int32], expected: [String: Read]?) throws {
        let window = LatticeClassifierWindow(ids: ids, labelSpans: [1..<3, 3..<5], separator: 5)
        let inputs = try LatticeWindowInputs(window: window, shape: Self.shape)
        guard let expected else {
            #expect(throws: RuntimeFailure.inferenceFailed) { try inputs.graphInputs(shape: Self.shape) }
            return
        }
        #expect(try inputs.graphInputs(shape: Self.shape).mapValues(LatticeProvidersTestSupport.read)
            == expected.mapValues(Optional.some))
    }

    static let logits16 = NDArray(scalars: [Float16(0.5), 2], shape: [2])
    @Test(arguments: [
        (2, [0.5, 2]),
        (1, [0.5]),
        (3, nil),
    ] as [(Int, [Float]?)])
    func rows(used: Int, expected: [Float]?) throws {
        guard let expected else {
            #expect(throws: RuntimeFailure.inferenceFailed) { try LatticeWindowForm.float16HiLo.rows(of: Self.logits16, used: used) }
            return
        }
        #expect(try LatticeWindowForm.float16HiLo.rows(of: Self.logits16, used: used) == expected)
    }
    #endif
}
