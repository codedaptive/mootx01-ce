import Foundation

extension InstalledModelPackage {
    /// Every regular file under `directory`, as package-relative paths. A
    /// symlink or another non-regular, non-directory entry is refused.
    ///
    /// - Throws: `InstalledModelPackageError`.
    public static func regularFiles(under directory: URL) throws -> Set<String> {
        let root = directory.standardizedFileURL.resolvingSymlinksInPath()
        var traversalFailed = false
        guard let enumerator = FileManager.default.enumerator(at: root,
            includingPropertiesForKeys: [.isRegularFileKey, .isDirectoryKey, .isSymbolicLinkKey],
            options: [], errorHandler: { _, _ in traversalFailed = true; return false }) else {
            throw InstalledModelPackageError("model package directory is unreadable")
        }
        var found = Set<String>()
        let prefix = root.path.hasSuffix("/") ? root.path : root.path + "/"
        for case let url as URL in enumerator {
            let values = try? url.resourceValues(forKeys: [.isRegularFileKey, .isDirectoryKey, .isSymbolicLinkKey])
            let path = url.standardizedFileURL.path
            guard path.hasPrefix(prefix) else { throw InstalledModelPackageError("model package directory is unreadable") }
            let relative = String(path.dropFirst(prefix.count))
            if values?.isSymbolicLink == true { throw InstalledModelPackageError("model package holds a symlink at \(relative)") }
            if values?.isDirectory == true { continue }
            guard values?.isRegularFile == true else {
                throw InstalledModelPackageError("model package holds a non-regular file at \(relative)")
            }
            found.insert(relative)
        }
        guard !traversalFailed else { throw InstalledModelPackageError("model package directory is unreadable") }
        return found
    }
}
