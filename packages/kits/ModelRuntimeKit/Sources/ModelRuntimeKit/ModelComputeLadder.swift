import Foundation

/// The compute ladder every model load walks. A model starts at its preferred
/// unit and only moves down: the Neural Engine, then the GPU, then the CPU as
/// the last resort. A move down is recorded with the reason the unit above
/// refused (`ModelPlacement`); it is never silent.
public enum ModelComputeLadder {
    /// The first line of `error`'s description: one rung's reason.
    public static func reason(_ error: any Error) -> String {
        String(String(describing: error).split(separator: "\n", maxSplits: 1).first ?? "")
    }

    static let excludedReason = "not tried for a resident base"

    public static func load<T>(
        model: String,
        preferring preferred: ModelComputeUnit,
        recordingIn placements: ModelPlacements = .shared,
        stoppingAt isEngineRefusal: (@Sendable (any Error) -> Bool)? = nil,
        excluding excluded: Set<ModelComputeUnit> = [],
        isolation: isolated (any Actor)? = #isolation,
        entry: (ModelComputeUnit) -> ModelCompiledEntry = { _ in .none },
        _ attempt: (ModelComputeUnit) async throws -> T
    ) async throws -> (value: T, placement: ModelPlacement) {
        let order = preferred.fallbackOrder.filter { !excluded.contains($0) }
        if let pin = ModelCompileAhead.pin {
            let value = try await pinned(model: model, order: order, pin: pin, stoppingAt: isEngineRefusal,
                                         entry: entry, attempt)
            let placement = ModelPlacement(model: model, requestedUnit: preferred, unit: pin.unit,
                fallbackReason: pin.unit == preferred ? nil : "\(preferred.rawValue): pinned compile of \(pin.unit.rawValue)")
            placements.record(placement)
            return (value, placement)
        }
        if order.isEmpty {
            throw NoRung(reason: preferred.fallbackOrder.map { "\($0.rawValue): \(excludedReason)" }.joined(separator: "; "))
        }
        let capture = ModelCompileAhead.missingCapture
        let skipReason = capture == nil ? ModelCompileAhead.notCompiledAtUseReason : ModelCompileAhead.compilingAheadReason
        var refusals: [String] = []
        var last: (any Error)?
        var skipped = false
        for (index, unit) in order.enumerated() {
            if entry(unit) == .missing {
                refusals.append("\(unit.rawValue): \(skipReason)")
                capture?.note(unit)
                skipped = true
                continue
            }
            do {
                let value = try await attempt(unit)
                let placement = ModelPlacement(model: model, requestedUnit: preferred, unit: unit,
                    fallbackReason: refusals.isEmpty ? nil : refusals.joined(separator: "; "))
                placements.record(placement)
                return (value, placement)
            } catch {
                if let ending = ending(error, on: unit, model: model, isEngineRefusal) { throw ending }
                if let capture, skipped, (error as? RuntimeFailure) == .assetMismatch {
                    order[(index + 1)...].filter { entry($0) == .missing }.forEach(capture.note)
                    throw error
                }
                refusals.append("\(unit.rawValue): \(reason(error))")
                last = error
            }
        }
        if let last, capture == nil || !skipped { throw last }
        if capture == nil { throw NoRung(reason: refusals.joined(separator: "; ")) }
        throw last == nil ? ModelCompileAhead.Waiting(model: model)
            : ModelCompileAhead.Waiting(model: model, reason: refusals.joined(separator: "; "))
    }

    private static func pinned<T>(
        model: String,
        order: [ModelComputeUnit],
        pin: ModelCompileAhead.Pin,
        stoppingAt isEngineRefusal: (@Sendable (any Error) -> Bool)?,
        isolation: isolated (any Actor)? = #isolation,
        entry: (ModelComputeUnit) -> ModelCompiledEntry,
        _ attempt: (ModelComputeUnit) async throws -> T
    ) async throws -> T {
        let unit = pin.unit
        guard order.contains(unit) else { throw ModelCompileAhead.NothingToCompile() }
        if pin.barred { throw ModelEngineRefusal(model: model, reason: ModelProcessPolicy.gpuLoadBarredReason) }
        switch entry(unit) {
        case .none:
            throw ModelCompileAhead.NothingToCompile()
        case .missing, .unreadable:
            return try await compiling(model: model, pin: pin, stoppingAt: isEngineRefusal, attempt)
        case .inPlace:
            do {
                let value = try await attempt(unit)
                pin.outcome = .alreadyCompiled
                return value
            } catch {
                if let ending = ending(error, on: unit, model: model, isEngineRefusal) { throw ending }
                guard [.missing, .unreadable].contains(entry(unit)) else { throw error }
                return try await compiling(model: model, pin: pin, stoppingAt: isEngineRefusal, attempt)
            }
        }
    }

    private static func compiling<T>(
        model: String,
        pin: ModelCompileAhead.Pin,
        stoppingAt isEngineRefusal: (@Sendable (any Error) -> Bool)?,
        isolation: isolated (any Actor)? = #isolation,
        _ attempt: (ModelComputeUnit) async throws -> T
    ) async throws -> T {
        pin.announce(model, pin.unit)
        do {
            let value = try await attempt(pin.unit)
            pin.outcome = .compiled
            return value
        } catch {
            throw ending(error, on: pin.unit, model: model, isEngineRefusal) ?? error
        }
    }

    private static func ending(
        _ error: any Error, on unit: ModelComputeUnit, model: String,
        _ isEngineRefusal: (@Sendable (any Error) -> Bool)?
    ) -> (any Error)? {
        if error is CancellationError || error is ModelEngineRefusal { return error }
        guard unit == .neuralEngine, let isEngineRefusal, isEngineRefusal(error) else { return nil }
        return ModelEngineRefusal(model: model, reason: reason(error))
    }
}
