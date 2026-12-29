// The members of Tests/LocusKitTests/TestStorage.swift this target uses, copied: SwiftPM does not share a source file between targets.
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

/// Test helpers that build a SQLite-backed storage over a temporary file, or a
/// caller-supplied URL, so each test file does not repeat the EstateConfiguration
/// boilerplate. Stores take an injected `any Storage`.
enum TestStorage {

    /// A fresh database URL inside `TestScratch.directory`; the scratch scope removes it.
    static func tempURL() -> URL {
        let name = "locuskit-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    /// Construct a SQLiteStorage over `url` with a fresh estate id per call.
    /// A reopen passes the same url and gets a new configuration over the same database.
    static func sqlite(_ url: URL) -> SQLiteStorage {
        // Valid temp paths never fail to open; force-try keeps the
        // common call sites terse. A caller that needs the open error
        // calls `sqliteThrowing(_:)` instead.
        return try! sqliteThrowing(url)
    }

    /// Throwing variant, for a caller that needs the error when the backend cannot open the file.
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
