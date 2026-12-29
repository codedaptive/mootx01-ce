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
}
