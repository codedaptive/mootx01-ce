@testable import FactExtractionKitProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Testing

@Suite struct GliclassEncodeInputsTests {
    static let embeddings = CoreAIValueDescription(shape: [1, 8, 4], scalar: .float16)
    static let attention = CoreAIValueDescription(shape: [1, 8], scalar: .float16)
    static let pool = CoreAIValueDescription(shape: [1, 3, 8], scalar: .float16)
    static let text = CoreAIValueDescription(shape: [1, 8], scalar: .float16)

    @Test(arguments: [
        (["embeddings": embeddings, "attention_mask": attention, "label_pool": pool], false, true),
        (["embeddings": embeddings, "attention_mask": attention, "label_pool": pool, "text_mask": text], true, true),
        (["embeddings": embeddings, "attention_mask": attention, "label_pool": pool], true, false),
        (["embeddings": embeddings, "attention_mask": attention, "label_pool": pool, "text_mask": text], false, false),
        (["embeddings": embeddings, "attention_mask": attention, "label_pool": pool,
          "text_mask": CoreAIValueDescription(shape: [1, 8], scalar: .int32)], true, false),
        (["embeddings": embeddings, "attention_mask": CoreAIValueDescription(shape: [1, 8], scalar: .int32), "label_pool": pool], false, false),
        (["embeddings": CoreAIValueDescription(shape: [1, 8, 5], scalar: .float16), "attention_mask": attention, "label_pool": pool], false, false),
        (["embeddings": embeddings, "attention_mask": attention, "label_pool": CoreAIValueDescription(shape: [1, 2, 8], scalar: .float16)],
         false, false),
        (["embeddings": embeddings, "attention_mask": attention, "label_pool": pool,
          "text_mask": CoreAIValueDescription(shape: [1, 16], scalar: .float16)], true, false),
        (["embeddings": embeddings, "attention_mask": attention], false, false),
        (["embeddings": embeddings, "attention_mask": CoreAIValueDescription(shape: [1, 8], scalar: .float32), "label_pool": pool],
         false, false),
    ] as [([String: CoreAIValueDescription], Bool, Bool)])
    func inputSet(inputs: [String: CoreAIValueDescription], textFeatures: Bool, accepted: Bool) throws {
        let check = { try GliclassEncodeInputs.check(inputs, length: 8, hidden: 4, labelCapacity: 3, textFeatures: textFeatures) }
        if accepted {
            try check()
        } else {
            #expect(throws: RuntimeFailure.assetMismatch) { try check() }
        }
    }
}
