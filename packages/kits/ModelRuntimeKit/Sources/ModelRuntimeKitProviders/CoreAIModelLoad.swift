#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit
import OSLog
import Synchronization

public enum CoreAIModelLoad {
    // The product's one log subsystem (MootProductIdentity.Logging.subsystem), spelled out so this kit
    // depends on no product library.
    static let logger = Logger(subsystem: "com.mootx01.kit", category: "ModelRuntimeKitProviders")

    private static let processGuard = Mutex<(any CoreAIEngineCompileGuard)?>(nil)

    /// The guard every engine rung in this process runs under, set once by the
    /// process before its first load; nil runs the engine rung unguarded.
    public static var engineGuard: (any CoreAIEngineCompileGuard)? {
        get { processGuard.withLock { $0 } }
        set { processGuard.withLock { $0 = newValue } }
    }

    /// The Core AI options a rung asks for: the engine or the GPU preferred,
    /// or the CPU only.
    static func options(_ unit: ModelComputeUnit) -> SpecializationOptions {
        switch unit {
        case .neuralEngine: SpecializationOptions(preferredComputeUnitKind: .neuralEngine)
        case .gpu: SpecializationOptions(preferredComputeUnitKind: .gpu)
        case .cpu: .cpuOnly
        }
    }

    @Sendable static func stopsAWaitingLoad(_ error: any Error) -> Bool {
        ModelProcessPolicy.isEngineRefusal(error) && !isCoreAIGPUFallback(error)
    }

    static func isCoreAIGPUFallback(_ error: any Error) -> Bool {
        let marker = CoreAIEngineMarkers.gpuFallbackMarker
        if let refusal = error as? any CoreAIMarkedRefusal { return refusal.markers.contains { $0.contains(marker) } }
        return String(describing: error).contains(marker) || (error as NSError).localizedDescription.contains(marker)
    }

    @TaskLocal static var compiledEntryDeleter: @Sendable (URL) throws -> Void = CoreAICompiledCache.deleteEntries

    public static func load<T>(_ url: URL, name: String, preferring preferred: ModelComputeUnit,
                               recordingIn placements: ModelPlacements = .shared,
                               rule: ModelProcessPolicy.EngineRefusalRule = ModelProcessPolicy.engineRefusalRule,
                               gpuFirst: Set<String> = ModelProcessPolicy.gpuFirstModels,
                               startUnit: ModelComputeUnit? = ModelProcessPolicy.startUnit,
                               refusedInProcess: @Sendable () -> Bool = { ModelProcessPolicy.engineRefusedInProcess },
                               noteRefusal: () -> Void = { ModelProcessPolicy.noteEngineRefusal() },
                               cacheRoot: URL = CoreAICompiledCache.defaultRoot,
                               engineRetryDelays: [Duration] = [],
                               _ compile: (SpecializationOptions) async throws -> T) async throws -> T {
        try await load([url], name: name, preferring: preferred, recordingIn: placements, rule: rule, gpuFirst: gpuFirst,
                       startUnit: startUnit, refusedInProcess: refusedInProcess, noteRefusal: noteRefusal,
                       cacheRoot: cacheRoot, engineRetryDelays: engineRetryDelays, compile)
    }

    public static func load<T>(_ assets: [URL], name: String, preferring preferred: ModelComputeUnit,
                               recordingIn placements: ModelPlacements = .shared,
                               rule: ModelProcessPolicy.EngineRefusalRule = ModelProcessPolicy.engineRefusalRule,
                               gpuFirst: Set<String> = ModelProcessPolicy.gpuFirstModels,
                               startUnit: ModelComputeUnit? = ModelProcessPolicy.startUnit,
                               refusedInProcess: @Sendable () -> Bool = { ModelProcessPolicy.engineRefusedInProcess },
                               noteRefusal: () -> Void = { ModelProcessPolicy.noteEngineRefusal() },
                               cacheRoot: URL = CoreAICompiledCache.defaultRoot,
                               engineRetryDelays: [Duration] = [],
                               excluding: Set<ModelComputeUnit> = [],
                               _ compile: (SpecializationOptions) async throws -> T) async throws -> T {
        guard !assets.isEmpty else { throw RuntimeFailure.unavailableBackend }
        for url in assets where !FileManager.default.fileExists(atPath: url.path) {
            logger.error("\(name, privacy: .public): no asset at \(url.path, privacy: .public)")
            throw RuntimeFailure.unavailableBackend
        }
        let preferred = ModelProcessPolicy.startingUnit(
            preferring: preferred == .neuralEngine && gpuFirst.contains(name) ? .gpu : preferred, startUnit: startUnit)
        let waits = rule == .wait
        let engineGuard = engineGuard
        func attempt(_ unit: ModelComputeUnit) async throws -> T {
            if ModelProcessPolicy.gpuBarred(rule: rule, unit: unit, refusedInProcess: refusedInProcess()) {
                throw ModelEngineRefusal(model: name, reason: ModelProcessPolicy.gpuLoadBarredReason)
            }
            return try await classingNotAModel {
                guard unit == .neuralEngine else { return try await compile(options(unit)) }
                return try await loadOnEngine(assets, by: engineGuard, cacheRoot: cacheRoot,
                                              engineRetryDelays: engineRetryDelays, compile)
            }
        }
        func ladder(_ attempt: (ModelComputeUnit) async throws -> T) async throws -> (value: T, placement: ModelPlacement) {
            try await ModelComputeLadder.load(model: name, preferring: preferred, recordingIn: placements,
                                              stoppingAt: waits ? stopsAWaitingLoad : nil, excluding: excluding,
                                              entry: { unitEntry($0, assets: assets, cacheRoot: cacheRoot) }, attempt)
        }
        do {
            let (value, placement) = if let pin = ModelCompileAhead.pinnedUnit {
                try await loadPinned(pin, assets: assets, cacheRoot: cacheRoot, name: name, ladder: ladder, attempt)
            } else {
                try await ladder(attempt)
            }
            placement.fellBack ? logger.fault("\(placement.description, privacy: .public)")
                : logger.info("\(placement.description, privacy: .public)")
            return value
        } catch let refused as ModelEngineRefusal {
            if refused.reason != ModelProcessPolicy.gpuLoadBarredReason { noteRefusal() }
            logger.fault("\(name, privacy: .public): \(refused.description, privacy: .public)")
            throw refused
        } catch {
            logger.error("\(name, privacy: .public): every unit from \(preferred.rawValue, privacy: .public) failed: \(String(describing: error), privacy: .public)")
            throw error
        }
    }

    public static func model(contentsOf url: URL, preferring preferred: ModelComputeUnit, name: String,
                             recordingIn placements: ModelPlacements = .shared) async throws -> AIModel {
        try await model(contentsOf: url, preferring: preferred, name: name, recordingIn: placements) { $0 }
    }

    public static func model<T>(contentsOf url: URL, preferring preferred: ModelComputeUnit, name: String,
                                recordingIn placements: ModelPlacements = .shared,
                                excluding: Set<ModelComputeUnit> = [],
                                loading: (AIModel) async throws -> T) async throws -> T {
        if let standIn = modelStandIn { return try await loading(standIn(url, preferred, name)) }
        return try await load([url], name: name, preferring: preferred, recordingIn: placements, excluding: excluding,
                              opening: { options in try await AIModel(contentsOf: url, options: options) },
                              loading: loading)
    }

    static func load<M, T>(_ assets: [URL], name: String, preferring preferred: ModelComputeUnit,
                           recordingIn placements: ModelPlacements,
                           rule: ModelProcessPolicy.EngineRefusalRule = ModelProcessPolicy.engineRefusalRule,
                           gpuFirst: Set<String> = ModelProcessPolicy.gpuFirstModels,
                           startUnit: ModelComputeUnit? = ModelProcessPolicy.startUnit,
                           refusedInProcess: @Sendable () -> Bool = { ModelProcessPolicy.engineRefusedInProcess },
                           cacheRoot: URL = CoreAICompiledCache.defaultRoot,
                           excluding: Set<ModelComputeUnit> = [],
                           opening open: (SpecializationOptions) async throws -> M,
                           loading: (M) async throws -> T) async throws -> T {
        try await load(assets, name: name, preferring: preferred, recordingIn: placements, rule: rule, gpuFirst: gpuFirst,
                       startUnit: startUnit, refusedInProcess: refusedInProcess, cacheRoot: cacheRoot,
                       excluding: excluding) { options in
            try await loading(open(options))
        }
    }
}
#endif
