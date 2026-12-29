import Foundation

/// A fresh device in the test case's scratch directory. `prefix` starts the
/// SQLite file name, so each suite's scratch files carry its own name.
public func makeDevice(_ name: String, prefix: String = "corpus-sync-engine-state-") async throws -> Device {
    let url = TestScratch.directory
        .appendingPathComponent("\(prefix)\(name)-\(UUID().uuidString).sqlite3")
    return try await openDevice(at: url)
}
