import Foundation

public func makeQueueRoot() throws -> URL {
    let root = FileManager.default.temporaryDirectory
        .appendingPathComponent("queuekit-tests-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    return root
}
