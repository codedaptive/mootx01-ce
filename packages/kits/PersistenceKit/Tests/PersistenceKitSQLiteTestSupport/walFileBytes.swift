import Foundation

public func walFileBytes(_ url: URL) throws -> Data {
    let wal = URL(fileURLWithPath: url.path + "-wal")
    guard FileManager.default.fileExists(atPath: wal.path) else { return Data() }
    return try Data(contentsOf: wal)
}
