import ModelRuntimeKit
import ModelRuntimeKitProviders

enum GliclassEncodeInputs {
    static func check(_ inputs: [String: CoreAIValueDescription], length: Int, hidden: Int, labelCapacity: Int,
                      textFeatures: Bool) throws {
        var expected = [
            "embeddings": CoreAIValueDescription(shape: [1, length, hidden], scalar: .float16),
            "attention_mask": CoreAIValueDescription(shape: [1, length], scalar: .float16),
            "label_pool": CoreAIValueDescription(shape: [1, labelCapacity, length], scalar: .float16),
        ]
        if textFeatures { expected["text_mask"] = CoreAIValueDescription(shape: [1, length], scalar: .float16) }
        guard inputs == expected else { throw RuntimeFailure.assetMismatch }
    }
}
