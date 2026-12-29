import FactExtractionKit
import ModelRuntimeKit

extension FactComputeUnit {
    /// The same unit in ModelRuntimeKit's ladder, which every fact-chain load
    /// walks (`CoreAIModelLoad`). The two spell each unit alike.
    var modelComputeUnit: ModelComputeUnit {
        switch self {
        case .neuralEngine: .neuralEngine
        case .gpu: .gpu
        case .cpu: .cpu
        }
    }
}
