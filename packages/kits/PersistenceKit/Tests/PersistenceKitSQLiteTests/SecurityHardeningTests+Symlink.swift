// SecurityHardeningTests+Symlink.swift
// SymlinkRefusalTests: the estate DB file symlink refusal, on open and on reopen.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
// @testable: the reopen tests drive the internal
// SQLiteConnection directly — its reopen() path has no public wrapper.
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - Estate DB file symlink refusal
//
// A symlink pre-planted at the database path must be refused before
// SQLiteOpen.sqliteOpenV2 is called. Allowing a symlink would redirect SQLite
// writes to an arbitrary file controlled by an attacker. Apple Data
// Protection (already applied in SQLiteConnection.init) covers the DB
// file at rest; this guard addresses the symlink-redirection attack
// surface, which is orthogonal to at-rest encryption.

@Suite("SecurityHardeningTests — DB file symlink refusal", .persistenceScratchDirectory)
struct SymlinkRefusalTests {

    /// A symlink pre-planted at the estate DB path must be refused with a
    /// `backendError` before `SQLiteOpen.sqliteOpenV2` is called. Allowing the open
    /// would write to the symlink's target rather than the intended location.
    @Test func refusesSymlinkAtDBPath() async throws {
        let (dir, dbURL) = try tempDBURL(tag: "symlink")
        // Plant a symlink at the DB path pointing at an innocuous file.
        let decoy = dir.appendingPathComponent("decoy.txt")
        FileManager.default.createFile(atPath: decoy.path, contents: Data("decoy".utf8))
        try FileManager.default.createSymbolicLink(at: dbURL, withDestinationURL: decoy)

        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        )
        // Opening must fail with a backend error naming the symlink threat.
        var threw = false
        do {
            _ = try SQLiteStorage(configuration: config)
        } catch StorageError.backendError(let underlying) where underlying.contains("symbolic link") {
            threw = true
        }
        #expect(threw, "SQLiteStorage.init must throw backendError for a symlink at the DB path")
    }

    /// Opening an already-existing regular (non-symlink) database file must
    /// succeed. This confirms the symlink guard does not block the
    /// normal open-existing-DB path.
    @Test func opensExistingRegularFile() async throws {
        let (_, dbURL) = try tempDBURL(tag: "existing")
        let config1 = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        )
        // First open creates the file.
        let s1 = try SQLiteStorage(configuration: config1)
        try await s1.open(schema: simpleSchema())
        // Second open of the same file must succeed.
        let config2 = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        )
        let s2 = try SQLiteStorage(configuration: config2)
        try await s2.open(schema: simpleSchema())
        // A basic round-trip confirms the estate is usable after reopen.
        let id = UUID()
        _ = try await s2.rowStore.insert(
            table: "items",
            values: ["id": .uuid(id), "label": .text("ok"), "flags": .bitmap(0)]
        )
        let rows = try await s2.rowStore.query(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil
        )
        #expect(rows.count == 1)
    }

    /// The symlink refusal must hold on the REOPEN path too. reopen()
    /// runs after VACUUM INTO + atomic swap (and after a failed swap, via the
    /// VI-01 recovery path); an attacker who plants a symlink at the DB path
    /// between close and reopen must be refused, not followed.
    @Test func refusesSymlinkOnReopen() throws {
        let (dir, dbURL) = try tempDBURL(tag: "reopen-symlink")
        let conn = try SQLiteConnection(url: dbURL, busyTimeout: 5.0)
        try conn.exec("CREATE TABLE t (x TEXT);") // materialize the DB file
        conn.close()

        // Swap a symlink in at the DB path while the connection is closed.
        let decoy = dir.appendingPathComponent("decoy.txt")
        let decoyBytes = Data("decoy".utf8)
        FileManager.default.createFile(atPath: decoy.path, contents: decoyBytes)
        try FileManager.default.removeItem(at: dbURL)
        try FileManager.default.createSymbolicLink(at: dbURL, withDestinationURL: decoy)

        var threw = false
        do {
            try conn.reopen()
        } catch StorageError.backendError(let underlying) where underlying.contains("symbolic link") {
            threw = true
        }
        #expect(threw, "reopen() must refuse a symlink at the DB path with a backendError")
        // The symlink target must be untouched — the refusal fired before
        // SQLiteOpen.sqliteOpenV2 could write through the link.
        #expect(try Data(contentsOf: decoy) == decoyBytes)
    }

    /// reopen() on a regular (non-symlink) file must
    /// still succeed — the shared guard must not break the normal
    /// close-then-reopen cycle the VACUUM swap path depends on.
    @Test func reopenSucceedsOnRegularFile() throws {
        let (_, dbURL) = try tempDBURL(tag: "reopen-regular")
        let conn = try SQLiteConnection(url: dbURL, busyTimeout: 5.0)
        try conn.exec("CREATE TABLE t (x TEXT);")
        conn.close()

        try conn.reopen()
        try conn.exec("INSERT INTO t VALUES ('ok');")
        conn.close()
    }
}
