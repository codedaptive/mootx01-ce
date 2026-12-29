#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit

extension CoreAIModelLoad {
    static func loadPinned<T, R>(_ pin: ModelComputeUnit, assets: [URL], cacheRoot: URL, name: String,
                                 ladder: ((ModelComputeUnit) async throws -> T) async throws -> R,
                                 _ attempt: (ModelComputeUnit) async throws -> T) async throws -> R {
        let pinnedInPlace = unitEntry(pin, assets: assets, cacheRoot: cacheRoot) == .inPlace
        let siblings = ModelComputeUnit.allCases.filter {
            $0 != pin && unitEntry($0, assets: assets, cacheRoot: cacheRoot) == .inPlace
        }
        var purge: CoreAIPurgedCompiledProgram?
        let result: Result<R, any Error> = await withoutActuallyEscaping(attempt) { attempt in
            func retryingPurge(_ unit: ModelComputeUnit) async throws -> T {
                do { return try await attempt(unit) }
                catch let cleared as CoreAIPurgedCompiledProgram {
                    if let first = purge {
                        throw CoreAIPurgedCompiledProgram(assets: first.assets, removed: first.removed,
                                                          entriesRemoved: first.entriesRemoved,
                                                          clearFailure: first.clearFailure,
                                                          againRemoved: cleared.entriesRemoved,
                                                          againClearFailure: cleared.clearFailure)
                    }
                    purge = cleared
                    if pinnedInPlace { throw cleared }
                    return try await retryingPurge(unit)
                }
            }
            do { return .success(try await ladder(retryingPurge)) } catch { return .failure(error) }
        }
        guard purge != nil else { return try result.get() }
        for unit in siblings where unitEntry(unit, assets: assets, cacheRoot: cacheRoot) != .inPlace {
            do { _ = try await attempt(unit) }
            catch let cancelled as CancellationError { throw cancelled }
            catch {
                logger.error("\(name, privacy: .public): cannot compile \(unit.rawValue, privacy: .public) again after the purge: \(String(describing: error), privacy: .public)")
            }
        }
        return try result.get()
    }
}
#endif
