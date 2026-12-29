import Foundation

extension ModelPackageDescriptor {
    /// Ensure a native loader cannot read unlisted checkpoint members after
    /// the manager verified only the descriptor's listed files.
    public func validateAssetCoverage(roots: [URL]) throws {
        let listed = Set(assets.map { Self.canonicalPath(URL(fileURLWithPath: $0.path)) })
        var required = Set<String>()
        for root in roots {
            guard root.isFileURL else { throw RuntimeFailure.assetMismatch }
            let resolved = root.standardizedFileURL.resolvingSymlinksInPath()
            var isDirectory: ObjCBool = false
            guard FileManager.default.fileExists(atPath: resolved.path, isDirectory: &isDirectory) else {
                throw RuntimeFailure.assetMismatch
            }
            if isDirectory.boolValue {
                required.formUnion(try Self.regularFilePaths(under: resolved))
            } else { required.insert(resolved.path) }
        }
        guard required.isSubset(of: listed) else { throw RuntimeFailure.assetMismatch }
    }

    private static func canonicalPath(_ url: URL) -> String {
        url.standardizedFileURL.resolvingSymlinksInPath().path
    }

    private static func regularFilePaths(under directory: URL) throws -> Set<String> {
        var traversalFailed = false
        guard let enumerator = FileManager.default.enumerator(at: directory,
            includingPropertiesForKeys: [.isRegularFileKey, .isSymbolicLinkKey],
            options: [], errorHandler: { _, _ in traversalFailed = true; return false }) else {
            throw RuntimeFailure.assetMismatch
        }
        var paths = Set<String>()
        for case let file as URL in enumerator {
            let values = try file.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey])
            guard values.isSymbolicLink != true else { throw RuntimeFailure.assetMismatch }
            if values.isRegularFile == true { paths.insert(canonicalPath(file)) }
        }
        guard !traversalFailed else { throw RuntimeFailure.assetMismatch }
        return paths
    }
}
