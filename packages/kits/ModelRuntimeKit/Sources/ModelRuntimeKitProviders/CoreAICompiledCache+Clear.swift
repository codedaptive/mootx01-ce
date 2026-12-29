#if canImport(Darwin)
import Darwin
import Foundation
#if os(macOS) && canImport(CoreAI)
import CoreAI
#endif

extension CoreAICompiledCache {
    @discardableResult
    public static func clear(package: URL, root: URL = defaultRoot, processNames: [String] = productProcessNames,
                             folderName: String = cacheFolderName(),
                             deleting: (URL) throws -> Void = deleteEntries) throws -> [URL] {
        let names = try entryNames(inPackage: package)
        for asset in try mainHashes(inPackage: package).map({ $0.deletingLastPathComponent() })
        where entry(asset: asset, root: root, folderName: folderName, readsEntry: { _ in true }) == .inPlace {
            try deleteCompiledEntries(of: asset, deleting: deleting)
        }
        let folders = processNames.contains(folderName) ? processNames : processNames + [folderName]
        return try clear(entryNames: names, root: root, processNames: folders)
    }

    @discardableResult
    public static func clear(entryNames names: [String], root: URL = defaultRoot,
                             processNames: [String] = productProcessNames) throws -> [URL] {
        var removed: [URL] = []
        try clear(entryNames: names, root: root, processNames: processNames, removed: &removed)
        return removed
    }

    static func clear(entryNames names: [String], root: URL, processNames: [String], removed: inout [URL]) throws {
        guard names.allSatisfy(isEntryName) else { throw ClearError(description: "not a compiled cache entry name") }
        guard processNames.allSatisfy(isProcessName) else { throw ClearError(description: "not a process name") }
        guard !names.isEmpty, try exists(root) else { return }
        guard try isRealDirectory(root) else {
            throw ClearError(description: "\(root.path) is not a real directory (a symbolic link or a file); "
                + "the compiled Core AI cache must be a directory itself")
        }
        let versions: [URL]
        do { versions = try FileManager.default.contentsOfDirectory(at: root, includingPropertiesForKeys: nil) }
        catch { throw ClearError(description: "cannot read \(root.path): \(error.localizedDescription)") }
        for version in versions.sorted(by: { $0.path < $1.path }) where try isRealDirectory(version) {
            for process in processNames {
                let directory = version.appendingPathComponent(process)
                guard try isRealDirectory(directory) else { continue }
                for name in names {
                    let entry = directory.appendingPathComponent(name)
                    guard try exists(entry) else { continue }
                    try FileManager.default.removeItem(at: entry)
                    removed.append(entry)
                }
            }
        }
    }

    @usableFromInline
    static func deleteEntries(_ asset: URL) throws {
        #if os(macOS) && canImport(CoreAI)
        try AIModelCache.default.deleteEntries(for: asset)
        #endif
    }

    static func exists(_ url: URL) throws -> Bool {
        var status = stat()
        if lstat(url.path, &status) == 0 { return true }
        let code = errno
        if code == ENOENT { return false }
        throw ClearError(description: "cannot look up \(url.path) (errno \(code))")
    }

    static func isRealDirectory(_ url: URL) throws -> Bool {
        var status = stat()
        if lstat(url.path, &status) != 0 {
            let code = errno
            if code == ENOENT { return false }
            throw ClearError(description: "cannot look up \(url.path) (errno \(code))")
        }
        return status.st_mode & S_IFMT == S_IFDIR
    }
}
#endif
