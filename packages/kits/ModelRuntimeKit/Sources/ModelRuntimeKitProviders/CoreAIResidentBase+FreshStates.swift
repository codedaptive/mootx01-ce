#if os(macOS) && canImport(CoreAI)
import CoreAI
import ModelRuntimeKit

extension CoreAIResidentBase {
    public func freshStates() throws -> StepStates {
        try Self.freshStates(layout: stepLayout)
    }

    static func freshStates(layout: ResidentStepLayout) throws(RuntimeFailure) -> StepStates {
        guard let count = LoRAElementCount.of(layout.shape) else { throw .assetMismatch }
        return Dictionary(uniqueKeysWithValues: layout.names.map { name in
            (name, NDArray(scalars: [Float16](repeating: 0, count: count), shape: layout.shape))
        })
    }
}
#endif
