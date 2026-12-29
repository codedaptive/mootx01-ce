#if canImport(Darwin)
import Foundation

public enum CompiledCacheFixture {
    public static let hex = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"

    public struct Seeded {
        public let root: URL
        public let package: URL
        public let asset: URL
        public let cache: URL
    }

    public static func seed(hashBytes: Int? = 32) throws -> Seeded {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("compiled-cache-\(UUID().uuidString)")
        let package = root.appendingPathComponent("package")
        let asset = package.appendingPathComponent("member/selector.aimodel")
        try fm.createDirectory(at: asset, withIntermediateDirectories: true)
        if let hashBytes { try Data((0..<hashBytes).map { UInt8($0) }).write(to: asset.appendingPathComponent("main.hash")) }
        return Seeded(root: root, package: package, asset: asset, cache: root.appendingPathComponent("cache"))
    }

    public static func makeEntry(_ cache: URL, _ relative: String) throws -> URL {
        let url = cache.appendingPathComponent(relative)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }
}
#endif
