import Foundation

extension ModelComputeUnit {
    public var unitBelow: ModelComputeUnit? {
        switch self {
        case .neuralEngine: .gpu
        case .gpu: .cpu
        case .cpu: nil
        }
    }
}
