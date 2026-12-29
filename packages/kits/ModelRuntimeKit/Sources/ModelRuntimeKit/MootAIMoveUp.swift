import Foundation

enum MootAIMoveUp {
    static func restart(movingUpTo unit: ModelComputeUnit, requested: ModelComputeUnit?, gpuFirst: Bool)
        -> (restart: Bool, startUnit: ModelComputeUnit?) {
        guard (requested ?? .neuralEngine).fallbackOrder.contains(unit), unit != .neuralEngine || !gpuFirst else {
            return (false, requested)
        }
        return (true, unit == .neuralEngine ? nil : unit)
    }
}
