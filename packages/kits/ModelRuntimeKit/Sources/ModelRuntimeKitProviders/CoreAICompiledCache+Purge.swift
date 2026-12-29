#if canImport(Darwin)
import Foundation

extension CoreAICompiledCache {
    @discardableResult
    public static func purge(package: URL, root: URL = defaultRoot, folderName: String = cacheFolderName(),
                             deleting: (URL) throws -> Void = deleteEntries) throws -> [URL] {
        let counted = try purgeCounted(package: package, root: root, folderName: folderName, deleting: deleting)
        if let failure = counted.failure { throw failure }
        return counted.assets
    }

    static func purgeCounted(package: URL, root: URL = defaultRoot, folderName: String = cacheFolderName(),
                             deleting: (URL) throws -> Void = deleteEntries) throws
        -> (assets: [URL], entries: Int, failure: (any Error)?) {
        let assets = try mainHashes(inPackage: package).map { $0.deletingLastPathComponent() }
        var deleteFailure: (any Error)?
        if root.standardizedFileURL == defaultRoot.standardizedFileURL {
            for asset in assets {
                do { try deleteCompiledEntries(of: asset, deleting: deleting) }
                catch { deleteFailure = deleteFailure ?? error }
            }
        }
        var removed: [URL] = []
        do {
            try clear(entryNames: entryNames(inPackage: package), root: root, processNames: [folderName],
                      removed: &removed)
            return (assets, removed.count, deleteFailure)
        } catch {
            let gone = fullyRemoved(assets, removed: removed, root: root, folderName: folderName)
            guard let deleteFailure else { return (gone, removed.count, error) }
            return (gone, removed.count, ClearError(description: "\(deleteFailure); \(error)"))
        }
    }

    private static func fullyRemoved(_ assets: [URL], removed: [URL], root: URL, folderName: String) -> [URL] {
        let names = Set(removed.map(\.lastPathComponent))
        guard let versions = try? FileManager.default
            .contentsOfDirectory(at: root, includingPropertiesForKeys: nil).filter(isRealDirectory) else { return [] }
        return assets.filter { asset in
            guard let name = try? entryName(hashFile: asset.appendingPathComponent("main.hash")),
                  names.contains(name) else { return false }
            let stayed = try? versions.contains {
                try exists($0.appendingPathComponent(folderName).appendingPathComponent(name))
            }
            return stayed == false
        }
    }

    static func deleteCompiledEntries(of asset: URL, deleting: (URL) throws -> Void) throws {
        do { try deleting(asset) }
        catch { throw ClearError(description: "cannot delete the compiled entries of \(asset.path): \(error.localizedDescription)") }
    }
}
#endif
