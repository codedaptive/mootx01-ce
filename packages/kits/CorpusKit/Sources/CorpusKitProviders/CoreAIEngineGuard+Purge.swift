#if canImport(OSLog) && canImport(Darwin)
import Foundation
import ModelRuntimeKitProviders
import MootProductIdentity
import OSLog

extension CoreAIEngineGuard {
    @TaskLocal static var purgeDeleter: (@Sendable (URL) throws -> Void)? = nil

    static func clearPurged(_ asset: URL, cacheRoot: URL) -> Int {
        do {
            if let purgeDeleter {
                return try CoreAICompiledCache.purge(package: asset, root: cacheRoot, deleting: purgeDeleter).count
            }
            return try CoreAICompiledCache.purge(package: asset, root: cacheRoot).count
        } catch {
            logClearFault("the purged specialization", asset: asset, error: error)
            return 0
        }
    }

    static func clearEntry(of asset: URL, cacheRoot: URL, folderName: String = CoreAICompiledCache.cacheFolderName()) -> Int {
        do {
            return try CoreAICompiledCache.clear(entryNames: CoreAICompiledCache.entryNames(inPackage: asset),
                root: cacheRoot, processNames: [folderName]).count
        } catch {
            logClearFault("the refused compile", asset: asset, error: error)
            return 0
        }
    }

    private static func logClearFault(_ subject: String, asset: URL, error: any Error) {
        Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKitProviders")
            .fault("\(subject, privacy: .public) of \(asset.path, privacy: .public) left a cache entry that could not be removed: \(String(describing: error), privacy: .public)")
    }
}
#endif
