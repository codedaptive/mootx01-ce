#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit

extension InferenceFunction.Outputs: ResidentStepLogits {
    consuming func logits() throws -> NDArray {
        guard let logits = remove("logits")?.ndArray else {
            throw FactExtractionError.inferenceFailed("NuExtract resident step returned no logits")
        }
        return logits
    }
}
#endif
