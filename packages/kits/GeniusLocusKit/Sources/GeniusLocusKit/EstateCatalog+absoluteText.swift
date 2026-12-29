import Foundation

extension EstateCatalog {

    static func absoluteText(_ path: URL) -> String {
        if isAbsolutePath(path.relativePath) { return path.relativePath }
        if isAbsolutePath(path.path) { return path.path }
        let current = splitPath(FileManager.default.currentDirectoryPath)
        return joinPath(current + splitPath(path.path))
    }
}
