// SynapseKitIntegrationTestSupport+ScratchTrait.swift
//
// Scratch directories: the `.scratchDirectory` trait, `scratchURL` and `makeScratchStorage`
// (ScratchDirectory: SynapseKitIntegrationTestSupport+ScratchDirectory.swift).

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

/// Gives each test case its own scratch directory and removes it afterwards,
/// whether the test passes, records a failure, or throws. Applied to a suite
/// it reaches every test in it (`isRecursive`), one directory per test case.
struct ScratchDirectoryTrait: SuiteTrait, TestTrait, TestScoping {
    var isRecursive: Bool { true }

    func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        let dir = try ScratchDirectory.make()
        defer { try? FileManager.default.removeItem(at: dir) }
        try await ScratchDirectory.$current.withValue(dir) {
            try await function()
        }
    }
}

extension Trait where Self == ScratchDirectoryTrait {
    /// One scratch directory per test case, removed when the test ends.
    static var scratchDirectory: Self { Self() }
}

/// A fresh, unique path `<prefix>-<uuid>.<suffix>` inside the running test's
/// scratch directory. Nothing is created at the path; the caller (or the code
/// under test) does. `suffix` may hold several dot-separated parts
/// (`"vectors.vec"`).
func scratchURL(_ prefix: String, _ suffix: String) -> URL {
    ScratchDirectory.active
        .appendingPathComponent("\(prefix)-\(UUID().uuidString).\(suffix)")
}

/// One scratch SQLite file per call, inside the running test's scratch
/// directory, so its `-wal` / `-shm` siblings are removed with it.
func makeScratchStorage() throws -> any Storage {
    let url = scratchURL("synapsekit-test", "sqlite3")
    return try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url, busyTimeout: 5.0)))
}
