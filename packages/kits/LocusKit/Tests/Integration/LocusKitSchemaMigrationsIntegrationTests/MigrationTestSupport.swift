import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import LocusKitSchemaMigrations

struct MigrationResolver: KGFactForeignKeyResolver {
    let resolve: @Sendable (String) -> UUID
    func lineageID(forStableSourceKey key: String) -> UUID { resolve(key) }
}

enum TestInstant {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)
}

enum TestScratch {
    @TaskLocal static var scope: URL?

    static var directory: URL {
        let fm = FileManager.default
        guard let dir = scope else {
            Issue.record("TestScratch.directory used outside a .scratchDirectory scope; add the trait to the suite")
            let unscoped = fm.temporaryDirectory
                .appendingPathComponent("locuskit-unscoped-\(UUID().uuidString)", isDirectory: true)
            try? fm.createDirectory(at: unscoped, withIntermediateDirectories: true)
            return unscoped
        }
        try? fm.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }
}

struct ScratchDirectoryTrait: SuiteTrait, TestTrait, TestScoping {
    var isRecursive: Bool { true }

    func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        guard testCase != nil else {
            try await function()
            return
        }
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("locuskit-test-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        try await TestScratch.$scope.withValue(dir) {
            try await function()
        }
    }
}

extension Trait where Self == ScratchDirectoryTrait {
    static var scratchDirectory: Self { Self() }
}

enum TestStorage {

    static func tempURL() -> URL {
        let name = "locuskit-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    static func sqlite(_ url: URL) -> SQLiteStorage {
        return try! sqliteThrowing(url)
    }

    static func sqliteThrowing(_ url: URL) throws -> SQLiteStorage {
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url)
        )
        return try SQLiteStorage(configuration: config)
    }

    static func tid(_ label: String) -> String {
        if UUID(uuidString: label) != nil { return label }
        var bytes = [UInt8](repeating: 0, count: 16)
        var h: UInt64 = 0xcbf29ce484222325
        for (i, b) in Array(label.utf8).enumerated() {
            h ^= UInt64(b); h = h &* 0x100000001b3
            bytes[i % 16] ^= UInt8(h & 0xff)
            bytes[(i + 7) % 16] ^= UInt8((h >> 32) & 0xff)
        }
        for i in 0..<16 {
            h ^= UInt64(bytes[i]); h = h &* 0x100000001b3
            bytes[i] = bytes[i] &+ UInt8(h & 0xff)
        }
        bytes[6] = (bytes[6] & 0x0f) | 0x40
        bytes[8] = (bytes[8] & 0x3f) | 0x80
        let hex = bytes.map { String(format: "%02x", $0) }.joined()
        let a = hex.prefix(8), b = hex.dropFirst(8).prefix(4), c = hex.dropFirst(12).prefix(4)
        let d = hex.dropFirst(16).prefix(4), e = hex.dropFirst(20).prefix(12)
        return "\(a)-\(b)-\(c)-\(d)-\(e)"
    }
}
