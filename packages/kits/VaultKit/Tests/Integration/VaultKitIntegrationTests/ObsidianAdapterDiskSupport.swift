import Testing
import Foundation

// Helpers the ObsidianAdapterDiskTests files share: temp vaults and note writes.

extension ObsidianAdapterDiskTests {

    /// Create a unique temp directory; caller removes it.
    func makeTempVault() -> URL {
        FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-obsidian-\(UUID().uuidString)", isDirectory: true)
    }

    func write(_ text: String, to url: URL) throws {
        try FileManager.default.createDirectory(
            at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try text.write(to: url, atomically: true, encoding: .utf8)
    }
}
