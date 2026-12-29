#if canImport(Darwin)
import Darwin
import Foundation

public enum CoreAICompiledCache {
    public static let productProcessNames = ["mootai", "mootx01", "mootx01-daemon"]

    public static var defaultRoot: URL {
        FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("coreai-cache", isDirectory: true)
    }

    public struct ClearError: LocalizedError, CustomStringConvertible {
        public let description: String
        public var errorDescription: String? { description }
    }

    public static func entryNames(inPackage package: URL) throws -> [String] {
        var names: [String] = []
        for file in try mainHashes(inPackage: package) {
            if let name = try entryName(hashFile: file) { names.append(name) }
        }
        return names.sorted()
    }

    public static func isEntryName(_ name: String) -> Bool {
        name.utf8.count == 64 && name.utf8.allSatisfy { (0x30...0x39).contains($0) || (0x61...0x66).contains($0) }
    }

    public static func isProcessName(_ name: String) -> Bool {
        !name.isEmpty && name != "." && name != ".." && !name.contains("/") && !name.contains("\u{0}")
    }

    public static func isMainHash(_ file: URL) -> Bool {
        file.lastPathComponent == "main.hash" && file.deletingLastPathComponent().pathExtension == "aimodel"
    }

    public static func entryName(hashFile file: URL) throws -> String? {
        let hash: Data
        do { hash = try Data(contentsOf: file) }
        catch { throw ClearError(description: "cannot read \(file.path): \(error.localizedDescription)") }
        guard hash.count == 32 else { return nil }
        return hash.map { String(format: "%02x", $0) }.joined()
    }

    static func mainHashes(inPackage package: URL) throws -> [URL] {
        var unreadable: URL?
        guard let walk = FileManager.default.enumerator(at: package, includingPropertiesForKeys: [.isRegularFileKey],
            options: [], errorHandler: { url, _ in unreadable = url; return false }) else {
            throw ClearError(description: "cannot walk \(package.path)")
        }
        var files: [URL] = []
        for case let file as URL in walk where isMainHash(file) { files.append(file) }
        if let unreadable { throw ClearError(description: "cannot read \(unreadable.path)") }
        return files
    }
}
#endif
