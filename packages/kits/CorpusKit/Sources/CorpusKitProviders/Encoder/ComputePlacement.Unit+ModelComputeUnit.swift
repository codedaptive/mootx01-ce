import CorpusKit
import ModelRuntimeKit

extension ComputePlacement.Unit {
    init(_ unit: ModelComputeUnit) {
        switch unit {
        case .neuralEngine: self = .neuralEngine
        case .gpu: self = .gpu
        case .cpu: self = .cpu
        }
    }

    var modelComputeUnit: ModelComputeUnit {
        switch self {
        case .neuralEngine: .neuralEngine
        case .gpu: .gpu
        case .cpu: .cpu
        }
    }
}
