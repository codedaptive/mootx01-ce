import Foundation

enum MootAIMoveDown {
    static func next(diedOn: ModelComputeUnit?, startUnit: ModelComputeUnit?, gpuFirst: Bool) -> ModelComputeUnit? {
        unit(diedOn: diedOn, startUnit: startUnit, gpuFirst: gpuFirst).unitBelow
    }

    static func unit(diedOn: ModelComputeUnit?, startUnit: ModelComputeUnit?, gpuFirst: Bool) -> ModelComputeUnit {
        diedOn ?? startUnit ?? (gpuFirst ? .gpu : .neuralEngine)
    }
}
