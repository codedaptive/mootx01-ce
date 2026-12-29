import Foundation

/// A directory standing in for an `.aimodel` (the guard clears its cache entry by name).
/// It writes no `main.hash`: given one, the engine guard's clear would remove the real
/// `~/Library/Caches/coreai-cache` entry that hash names, under this process's name.
public func asset() throws -> URL {
    let url = FileManager.default.temporaryDirectory.appendingPathComponent("ladder-\(UUID().uuidString)/model.aimodel")
    try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    try Data("not a model".utf8).write(to: url.appendingPathComponent("weights.bin"))
    return url
}
