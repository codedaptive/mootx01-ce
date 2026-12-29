#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

extension CoreAIModelLoad {
    @TaskLocal static var engineRetryWait: @Sendable (Duration) async throws -> Void = { try await Task.sleep(for: $0) }

    public static func loadOnEngine<T>(_ assets: [URL], by engineGuard: (any CoreAIEngineCompileGuard)?, cacheRoot: URL,
                                       engineRetryDelays: [Duration],
                                       _ compile: (SpecializationOptions) async throws -> T) async throws -> T {
        var delays = engineRetryDelays[...]
        while true {
            do {
                return try await engineTry(assets, by: engineGuard, cacheRoot: cacheRoot) { try await compile(options(.neuralEngine)) }
            } catch {
                guard stopsAWaitingLoad(error), let delay = delays.popFirst() else { throw error }
                try await engineRetryWait(delay)
            }
        }
    }

    private static func engineTry<T>(_ assets: [URL], by engineGuard: (any CoreAIEngineCompileGuard)?, cacheRoot: URL,
                                     _ compile: () async throws -> T) async throws -> T {
        do {
            guard let engineGuard else { return try await compile() }
            return try await guarded(assets[...], by: engineGuard, compile)
        } catch {
            guard let clear = clearAfterEngineFailure(error, assets: assets, cacheRoot: cacheRoot),
                  ModelCompileAhead.pinnedUnit != nil else { throw error }
            throw clear
        }
    }

    private static func guarded<T>(_ assets: ArraySlice<URL>, by engineGuard: any CoreAIEngineCompileGuard,
                                   _ body: () async throws -> T) async throws -> T {
        guard let asset = assets.first else { return try await body() }
        return try await engineGuard.compile(asset) { try await guarded(assets.dropFirst(), by: engineGuard, body) }
    }

    @discardableResult
    static func clearAfterEngineFailure(_ error: any Error, assets: [URL], cacheRoot: URL) -> CoreAIPurgedCompiledProgram? {
        let pinned = ModelCompileAhead.pinnedUnit != nil
        guard ModelCompileAhead.isCapturingMissing || pinned, !(error is CancellationError),
              !ModelProcessPolicy.isEngineRefusal(error), CoreAICompiledCache.isPurgedSpecialization(error) else { return nil }
        var clear = CoreAIPurgedCompiledProgram(assets: assets.map(\.lastPathComponent).joined(separator: ", "))
        for asset in assets {
            do {
                let purged = try CoreAICompiledCache.purgeCounted(package: asset, root: cacheRoot, deleting: compiledEntryDeleter)
                clear.removed += purged.assets.count
                clear.entriesRemoved += purged.entries
                if let failure = purged.failure { noteClearFailure(failure, asset: asset, in: &clear) }
            } catch { noteClearFailure(error, asset: asset, in: &clear) }
        }
        if !pinned { ModelCompileAhead.noteMissing(.neuralEngine) }
        return clear
    }

    private static func noteClearFailure(_ error: any Error, asset: URL, in clear: inout CoreAIPurgedCompiledProgram) {
        logger.error("\(asset.lastPathComponent, privacy: .public): cannot clear the purged compiled program: \(String(describing: error), privacy: .public)")
        clear.clearFailure = clear.clearFailure.map { "\($0); \(error)" } ?? String(describing: error)
    }
}
#endif
