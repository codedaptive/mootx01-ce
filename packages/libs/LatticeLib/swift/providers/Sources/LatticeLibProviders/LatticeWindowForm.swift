import ModelRuntimeKit
import ModelRuntimeKitProviders

enum LatticeWindowForm: Equatable, Sendable {
    case float16HiLo

    init(inputs: [String: CoreAIValueDescription], outputs: [String: CoreAIValueDescription],
         shape: LatticeClassifierShape) throws {
        guard inputs == Self.inputs(shape: shape), outputs == Self.outputs(shape: shape) else {
            throw RuntimeFailure.assetMismatch
        }
        self = .float16HiLo
    }

    private static func outputs(shape: LatticeClassifierShape) -> [String: CoreAIValueDescription] {
        ["logits": CoreAIValueDescription(shape: [shape.labelCapacity], scalar: .float16)]
    }

    private static func inputs(shape: LatticeClassifierShape) -> [String: CoreAIValueDescription] {
        let row = [1, shape.sequenceLength], pool = [1, shape.labelCapacity, shape.sequenceLength]
        return ["input_hi": CoreAIValueDescription(shape: row, scalar: .float16),
                "input_lo": CoreAIValueDescription(shape: row, scalar: .float16),
                "attention_mask": CoreAIValueDescription(shape: row, scalar: .float16),
                "segment_ids": CoreAIValueDescription(shape: row, scalar: .float16),
                "label_pool": CoreAIValueDescription(shape: pool, scalar: .float16)]
    }
}
