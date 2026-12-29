// StorageMaintenanceTests+Geometry.swift
// StorageMaintenanceTests: geometry normalization, then the production-sized estate gate. Not in Support/: the gate finds its fixtures by this file's #filePath depth.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SQLCipher
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

extension StorageMaintenanceTests {

    // MARK: - Geometry normalization followed by VACUUM, one session

    /// Contract guard: `normalizeGeometry` must leave the connection it reopened
    /// usable for a subsequent VACUUM, in the SAME session.
    ///
    /// Normalization swaps the estate file by rename and reopens the connection on
    /// the new inode, then removes the pre-swap sidecars. Callers rely on being able
    /// to run maintenance immediately afterwards — `completeSharedContentReclaim`
    /// does exactly that — so the reopened connection must be fully live.
    ///
    /// Verified against a copy of a real 4.6 GB estate during the beta-16
    /// investigation as well as at this fixture size; both pass. This test pins the
    /// invariant so a future change to the swap/reopen/cleanup order cannot silently
    /// break the reclaim path.
    @Test func normalizeGeometryLeavesTheConnectionUsableForVacuum() async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-geo-vacuum")
        let dbURL = dir.appendingPathComponent("estate.sqlite")

        try makeForeignGeometryFile(at: dbURL, rows: 500)
        let reserveBefore = try Data(contentsOf: dbURL)[20]
        #expect(reserveBefore == 12, "fixture must carry foreign geometry")

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
        try await storage.open(schema: schema)

        let geometry = try await storage.normalizeGeometry()
        #expect(geometry.normalized, "reserve=12 estate must be normalized")
        #expect(try Data(contentsOf: dbURL)[20] == 0, "reserve must be 0 after normalization")

        // The failure this test exists for: VACUUM on the same connection, in the
        // same session, immediately after normalization.
        let report = try await storage.performMaintenance()
        #expect(report.performed, "VACUUM must run on the connection normalization reopened")
        await storage.close()
    }

    /// `normalizeGeometry` ATTACHes a sibling file named in a quoted SQL
    /// literal. An estate directory whose name holds a quote that a combining
    /// mark (U+0301) joins into one Character still normalizes: the quote is
    /// doubled by scalar, so the literal does not close early.
    @Test func normalizeGeometryQuotesTheSiblingPathByScalar() async throws {
        let parent = try PersistenceScratchDirectory.directory("pk-geo-quote")
        let dir = parent.appendingPathComponent("it'\u{301}s")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let dbURL = dir.appendingPathComponent("estate.sqlite")
        try makeForeignGeometryFile(at: dbURL, rows: 50)

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
        try await storage.open(schema: schema)
        let geometry = try await storage.normalizeGeometry()
        #expect(geometry.normalized)
        #expect(try Data(contentsOf: dbURL)[20] == 0)
        await storage.close()
    }

    // MARK: - Production-sized estate gate

    /// Gate for the VACUUM SQLITE_CANTOPEN failure on large estates.
    /// Opens a .gitignored copy of the production estate (4.3 GB) and asserts
    /// performMaintenance() does not throw.
    /// Skips gracefully when the fixture is absent (CI, other machines).
    @Test func vacuumSucceedsOnProductionSizedEstate() async throws {
        let testFileURL = URL(fileURLWithPath: #filePath)
        let fixturesDir = testFileURL
            .deletingLastPathComponent()            // PersistenceKitSQLiteTests/
            .deletingLastPathComponent()            // Tests/
            .appendingPathComponent("fixtures/production-estate")
        let masterURL = fixturesDir.appendingPathComponent("master/estate.sqlite")
        let cloneURL  = fixturesDir.appendingPathComponent("clone/estate.sqlite")
        guard FileManager.default.fileExists(atPath: masterURL.path) else { return }
        // The clone directory goes with the clone, on every path: registered
        // before it is made, so a failed copy leaves nothing in the fixtures.
        let cloneDir = cloneURL.deletingLastPathComponent()
        try? FileManager.default.removeItem(at: cloneDir)
        defer { try? FileManager.default.removeItem(at: cloneDir) }
        try FileManager.default.createDirectory(at: cloneDir, withIntermediateDirectories: true)
        try FileManager.default.copyItem(at: masterURL, to: cloneURL)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: cloneURL, busyTimeout: 30.0)))
        // Must not throw.
        let report = try await storage.performMaintenance()
        #expect(report.performed)
        #expect(report.reclaimedBytes >= 0)
        await storage.close()
    }
}
