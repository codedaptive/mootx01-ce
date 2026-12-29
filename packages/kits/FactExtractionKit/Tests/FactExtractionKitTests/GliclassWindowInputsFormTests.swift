import FactExtractionKit
@testable import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Testing
#if os(macOS) && canImport(CoreAI)
import CoreAI
#endif

@Suite struct GliclassWindowInputsFormTests {
    static let f16 = CoreAIValueDescription(shape: [1, 8], scalar: .float16)
    static let i32 = CoreAIValueDescription(shape: [1, 8], scalar: .int32)
    @Test(arguments: [
        (["input_hi": f16, "input_lo": f16, "segment_ids": f16], GliclassWindowInputs.EmbedForm.float16HiLo),
        (["input_ids": i32, "segment_ids": i32], .int32IDs),
        (["input_ids": i32], nil),
        (["input_hi": f16, "input_lo": f16], nil),
        (["input_hi": f16, "input_lo": f16, "segment_ids": f16, "input_ids": i32], nil),
        ([:], nil),
        (["input_ids": CoreAIValueDescription(shape: [1, 8], scalar: .int16), "segment_ids": i32], nil),
        (["input_hi": f16, "input_lo": f16, "segment_ids": i32], nil),
        (["input_ids": i32, "segment_ids": CoreAIValueDescription(shape: [1, 16], scalar: .int32)], nil),
        (["input_hi": f16, "input_lo": CoreAIValueDescription(shape: [8], scalar: .float16), "segment_ids": f16], nil),
        (["input_ids": CoreAIValueDescription(shape: [], scalar: .other), "segment_ids": i32], nil),
        (["input_hi": f16, "input_lo": f16, "segment_ids": CoreAIValueDescription(shape: [1, 8], scalar: .float32)], nil),
    ] as [([String: CoreAIValueDescription], GliclassWindowInputs.EmbedForm?)])
    func embedForm(inputs: [String: CoreAIValueDescription], expected: GliclassWindowInputs.EmbedForm?) throws {
        guard let expected else {
            #expect(throws: RuntimeFailure.assetMismatch) { try GliclassWindowInputs.EmbedForm(inputs: inputs, length: 8) }
            return
        }
        let form = try GliclassWindowInputs.EmbedForm(inputs: inputs, length: 8)
        #expect(form == expected)
        #expect(form.inputNames == Set(inputs.keys))
    }

    #if os(macOS) && canImport(CoreAI)
    typealias Read = ArcticIDFormTests.Read
    static let ids: [Int32] = [50_281, 512, 2_047, 2_048, 0, 50_282]
    static let segments: [Double] = [0, 0, 1, 1, 1, 1, 1, 1]
    @Test(arguments: [
        (ids, GliclassWindowInputs.EmbedForm.int32IDs, [
            "input_ids": Read(scalar: .int32, shape: [1, 8], values: [50_281, 512, 2_047, 2_048, 0, 50_282, 50_283, 50_283]),
            "segment_ids": Read(scalar: .int32, shape: [1, 8], values: segments)]),
        (ids, .float16HiLo, [
            "input_hi": Read(scalar: .float16, shape: [1, 8], values: [196, 2, 7, 8, 0, 196, 196, 196]),
            "input_lo": Read(scalar: .float16, shape: [1, 8], values: [105, 0, 255, 0, 0, 106, 107, 107]),
            "segment_ids": Read(scalar: .float16, shape: [1, 8], values: segments)]),
        ([600_000], .int32IDs, [
            "input_ids": Read(scalar: .int32, shape: [1, 8], values: [600_000, 50_283, 50_283, 50_283, 50_283, 50_283, 50_283, 50_283]),
            "segment_ids": Read(scalar: .int32, shape: [1, 8], values: segments)]),
        ([600_000], .float16HiLo, nil),
    ] as [([Int32], GliclassWindowInputs.EmbedForm, [String: Read]?)])
    func embedInputs(ids: [Int32], form: GliclassWindowInputs.EmbedForm, expected: [String: Read]?) throws {
        let shape = GliclassRuntimeShape(labelCapacity: 1, sequenceLength: 8, temperature: 1, classTokenPooling: .first)
        let inputs = try GliclassWindowInputs(window: GliclassWindow(ids: ids, labelSpans: [1..<2], separator: 2), shape: shape,
                                             pad: 50_283, textFeatures: false)
        guard let expected else {
            #expect(throws: RuntimeFailure.inferenceFailed) { try inputs.embedInputs(form: form) }
            return
        }
        #expect(try inputs.embedInputs(form: form).mapValues(ArcticIDFormTests.read) == expected.mapValues(Optional.some))
    }
    #endif

    @Test func fp16MemberReceipt() throws {
        let receipt = try ModelPackageReceipt(data: Data(#"""
            {"schema_version":1,"measured_peak_bytes":82195340,"runs":3,"method":"--filter GliclassFP16LiveIntegrationTests in packages/kits/FactExtractionKit through make test-one; the larger of the footprint peak and the installed bytes","compute_unit_requested":"neural-engine (Core AI, engine preferred)","footprint_peak_bytes":69485456,"installed_floor_bytes":82195340,"filter":"GliclassFP16LiveIntegrationTests","reference_max_abs_probability":0.009737584508040131,"reference_spans":64}
            """#.utf8))
        #expect(receipt.measuredPeakBytes == 82_195_340)
    }
}
