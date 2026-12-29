import Foundation

/// A fresh temporary directory for one test, named `<prefix>-<UUID>`. The caller removes it.
public func makeScratchDirectory(prefix: String = "ee-scratch") throws -> URL {
    let dir = FileManager.default.temporaryDirectory
        .appendingPathComponent("\(prefix)-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
}
