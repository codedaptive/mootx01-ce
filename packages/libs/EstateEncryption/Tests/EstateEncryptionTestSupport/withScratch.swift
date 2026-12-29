import Foundation

/// Runs `body` with a fresh scratch directory under the system temp directory. The name carries
/// this process, the test and a UUID, so parallel tests never share one. The directory is removed
/// afterwards, including when an expectation fails.
public func withScratch<T>(_ name: String, _ body: (URL) throws -> T) throws -> T {
    let dir = FileManager.default.temporaryDirectory.appendingPathComponent(
        "estate-convert-cli-\(getpid())-\(name)-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: dir) }
    return try body(dir)
}
