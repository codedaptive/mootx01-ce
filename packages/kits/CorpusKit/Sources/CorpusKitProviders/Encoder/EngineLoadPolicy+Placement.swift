import CorpusKit
import ModelRuntimeKit

extension EngineLoadPolicy {
    func placement(_ recorded: ModelPlacement?, requested: ComputePlacement.Unit,
                   preferred: ComputePlacement.Unit) -> ComputePlacement {
        let unit = recorded.map { ComputePlacement.Unit($0.unit) }
            ?? ModelCompileAhead.pinnedUnit.map(ComputePlacement.Unit.init) ?? preferred
        if gpuOnly && requested == .neuralEngine { return .fallback(unit, reason: Self.gpuOnlyReason) }
        if unit == requested { return .on(unit) }
        return .fallback(unit, reason: recorded?.fallbackReason ?? "")
    }
}
