import Foundation

extension ModelCompileAhead {
    static func compileUnits(
        model: String, units: [ModelComputeUnit],
        announce: @escaping @Sendable (_ model: String, _ unit: ModelComputeUnit) -> Void,
        refusedInProcess: @Sendable () -> Bool = { ModelProcessPolicy.engineRefusedInProcess },
        _ load: (ModelComputeUnit) async throws -> Void
    ) async -> [ModelUnitCompile] {
        var engineRefused = false
        var compiles: [ModelUnitCompile] = []
        for unit in units {
            let pin = Pin(unit: unit, barred: unit == .gpu && (engineRefused || refusedInProcess()),
                          announce: announce)
            do {
                try await $pin.withValue(pin) { try await load(unit) }
                compiles.append(ModelUnitCompile(model: model, unit: unit, outcome: pin.outcome))
            } catch {
                engineRefused = engineRefused || (unit == .neuralEngine && error is ModelEngineRefusal)
                compiles.append(ModelUnitCompile(model: model, unit: unit, outcome: outcome(of: error, barred: pin.barred)))
            }
        }
        return compiles
    }

    private static func outcome(of error: any Error, barred: Bool) -> ModelUnitCompile.Outcome {
        if error is NothingToCompile { return .nothingToCompile }
        return barred ? .barredByEngineRefusal : .failed(ModelComputeLadder.reason(error))
    }
}
