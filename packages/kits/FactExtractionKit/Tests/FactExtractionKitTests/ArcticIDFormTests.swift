#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Testing
@testable import FactExtractionKitProviders

@Suite struct ArcticIDFormTests {
    struct Read: Equatable {
        let scalar: CoreAIScalar
        let shape: [Int]
        let values: [Double]
    }

    static let ids16 = CoreAIValueDescription(shape: [1, 128], scalar: .int16)
    static let plane = CoreAIValueDescription(shape: [1, 128], scalar: .float16)
    @Test(arguments: [
        (["input_ids": ids16, "attention_mask": plane], ArcticMemberTokenizer.File.vocabTxt, ArcticIDForm.int16IDs),
        (["input_hi": plane, "input_lo": plane, "attention_mask": plane], .vocabTxt, .float16HiLo),
        (["input_hi": plane, "input_lo": plane, "attention_mask": plane], .tokenizerJSON, .float16HiLo),
        (["input_ids": ids16, "attention_mask": plane], .tokenizerJSON, nil),
        (["input_ids": plane, "attention_mask": plane], .vocabTxt, nil),
        (["input_ids": ids16, "attention_mask": ids16], .vocabTxt, nil),
        (["input_ids": CoreAIValueDescription(shape: [1, 256], scalar: .int16), "attention_mask": plane], .vocabTxt, nil),
        (["input_hi": plane, "input_lo": CoreAIValueDescription(shape: [128], scalar: .float16), "attention_mask": plane], .vocabTxt, nil),
        (["input_ids": ids16], .vocabTxt, nil),
        (["input_hi": plane, "input_lo": plane], .vocabTxt, nil),
        (["input_ids": ids16, "attention_mask": plane, "token_type_ids": ids16], .vocabTxt, nil),
        (["input_ids": ids16, "input_hi": plane, "input_lo": plane, "attention_mask": plane], .vocabTxt, nil),
        (["input_ids": CoreAIValueDescription(shape: [1, 128], scalar: .int32), "attention_mask": CoreAIValueDescription(shape: [1, 128], scalar: .int32)], .vocabTxt, nil),
        (["input_ids": CoreAIValueDescription(shape: [1, 128], scalar: .int32)], .vocabTxt, nil),
        (["input_hi": plane, "input_lo": plane, "attention_mask": CoreAIValueDescription(shape: [1, 128], scalar: .float32)],
         .vocabTxt, nil)
    ] as [([String: CoreAIValueDescription], ArcticMemberTokenizer.File, ArcticIDForm?)])
    func member(inputs: [String: CoreAIValueDescription], tokenizer: ArcticMemberTokenizer.File, expected: ArcticIDForm?) throws {
        guard let expected else {
            #expect(throws: RuntimeFailure.assetMismatch) { try ArcticIDForm.member(inputs, length: 128, tokenizer: tokenizer) }
            return
        }
        #expect(try ArcticIDForm.member(inputs, length: 128, tokenizer: tokenizer) == expected)
    }

    static let int32 = CoreAIValueDescription(shape: [1, 512], scalar: .int32)
    static let float32 = CoreAIValueDescription(shape: [1, 512], scalar: .float32)
    static let half = CoreAIValueDescription(shape: [1, 512], scalar: .float16)
    @Test(arguments: [
        (["input_ids": int32, "attention_mask": int32], ArcticIDForm.int32IDs),
        (["input_ids": float32, "attention_mask": float32], nil),
        (["input_ids": half, "attention_mask": half], nil),
        (["input_ids": int32, "attention_mask": half], nil),
        (["input_ids": CoreAIValueDescription(shape: [1, 256], scalar: .int32),
          "attention_mask": CoreAIValueDescription(shape: [1, 256], scalar: .int32)], nil),
        (["input_ids": int32], nil),
        (["input_ids": int32, "attention_mask": int32, "token_type_ids": int32], nil),
        (["input_hi": half, "input_lo": half, "attention_mask": half], nil)
    ] as [([String: CoreAIValueDescription], ArcticIDForm?)])
    func standalone(inputs: [String: CoreAIValueDescription], expected: ArcticIDForm?) throws {
        guard let expected else {
            #expect(throws: RuntimeFailure.assetMismatch) { try ArcticIDForm.standalone(inputs, length: 512) }
            return
        }
        #expect(try ArcticIDForm.standalone(inputs, length: 512) == expected)
    }

    static let mask: [Double] = [1, 1, 1, 0, 0, 0, 0, 0]
    /// Tokens [101, 2023, 102], pad 0, length 8; 2023 = 7 * 256 + 231.
    @Test(arguments: [
        (ArcticIDForm.int32IDs, ["input_ids": Read(scalar: .int32, shape: [1, 8], values: [101, 2023, 102, 0, 0, 0, 0, 0]),
                                 "attention_mask": Read(scalar: .int32, shape: [1, 8], values: mask)]),
        (.int16IDs, ["input_ids": Read(scalar: .int16, shape: [1, 8], values: [101, 2023, 102, 0, 0, 0, 0, 0]),
                     "attention_mask": Read(scalar: .float16, shape: [1, 8], values: mask)]),
        (.float16HiLo, ["input_hi": Read(scalar: .float16, shape: [1, 8], values: [0, 7, 0, 0, 0, 0, 0, 0]),
                        "input_lo": Read(scalar: .float16, shape: [1, 8], values: [101, 231, 102, 0, 0, 0, 0, 0]),
                        "attention_mask": Read(scalar: .float16, shape: [1, 8], values: mask)])
    ] as [(ArcticIDForm, [String: Read])]) func inputs(form: ArcticIDForm, expected: [String: Read]) throws {
        let inputs = try form.inputs(tokens: [101, 2023, 102], padTokenID: 0, length: 8)
        #expect(inputs.mapValues(Self.read) == expected.mapValues(Optional.some))
    }

    /// The refusals: over `length` tokens, or an id the form cannot carry.
    @Test(arguments: [
        (ArcticIDForm.int32IDs, Array(repeating: Int32(100), count: 9), RuntimeFailure.requestLimitExceeded),
        (.int16IDs, Array(repeating: 100, count: 9), .requestLimitExceeded),
        (.float16HiLo, Array(repeating: 100, count: 9), .requestLimitExceeded),
        (.int16IDs, [101, 40_000, 102], .inferenceFailed),
        (.float16HiLo, [101, 524_288, 102], .inferenceFailed),
        (.float16HiLo, [-1], .inferenceFailed)
    ] as [(ArcticIDForm, [Int32], RuntimeFailure)]) func inputsRefusal(form: ArcticIDForm, tokens: [Int32], expected: RuntimeFailure) {
        #expect(throws: expected) { try form.inputs(tokens: tokens, padTokenID: 0, length: 8) }
    }

    /// `array`'s type, shape and values; nil for a type these forms never build.
    static func read(_ array: NDArray) -> Read? {
        var values: [Double] = []
        switch array.scalarType {
        case .int16:
            guard let view = array.view(as: Int16.self).contiguousElements else { return nil }
            for index in 0..<view.count { values.append(Double(view[index])) }
            return Read(scalar: .int16, shape: array.shape, values: values)
        case .int32:
            guard let view = array.view(as: Int32.self).contiguousElements else { return nil }
            for index in 0..<view.count { values.append(Double(view[index])) }
            return Read(scalar: .int32, shape: array.shape, values: values)
        case .float16:
            guard let view = array.view(as: Float16.self).contiguousElements else { return nil }
            for index in 0..<view.count { values.append(Double(view[index])) }
            return Read(scalar: .float16, shape: array.shape, values: values)
        default:
            return nil
        }
    }
}
#endif
