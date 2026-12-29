// EstateFormatFixtures.swift (integration)
//
// Estate fixtures and byte snapshots for this folder's format-stamp tests: a
// suite that conforms calls them as `Self.makeEstate`, `Self.snapshot` and the rest.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import LocusKit
import SQLite3
import Testing
@testable import GeniusLocusKit
@testable import aria_mcp

/// The owner `run()` passes to both `Estate.create` and `kit.open`.
private let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-owner")

/// The time `Estate.create` and the stamp row record. Fixed so a fixture is
/// deterministic. No assertion reads the value back.
private let stampTime = Date(timeIntervalSince1970: 0)

/// The bytes of an estate's main file and its WAL. A missing file and an empty
/// file both read as no bytes, so an absent `-wal` after close compares equal
/// to a zero-length one. `-shm` is not part of the snapshot.
struct Snapshot: Equatable {
    let main: Data
    let wal: Data
}

/// A suite that builds SQLite estate fixtures and snapshots their bytes.
protocol EstateFormatFixtures {}

extension EstateFormatFixtures {
    /// One format minor below the runtime's current format. Computed, so the
    /// case still means "older" when the current format moves.
    static var older: EstateFormatVersion {
        EstateFormatVersion(
            major: EstateFormatVersion.current.major,
            minor: EstateFormatVersion.current.minor - 1)
    }

    static var newer: EstateFormatVersion {
        EstateFormatVersion(
            major: EstateFormatVersion.current.major,
            minor: EstateFormatVersion.current.minor + 1)
    }

    /// A fresh directory under the system temporary directory. The caller removes it.
    static func makeDirectory() throws -> URL {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("aria-mcp-format-stamp-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }

    /// Builds an initialised estate at `<directory>/estate.sqlite` and closes it.
    /// `Estate.create` writes the LocusKit ledger; a non-nil `stamp` then writes the
    /// GLK format row, and nil leaves the estate unstamped.
    ///
    /// The file is absent when the storage is constructed, so the format check
    /// does not run for the fixture. The storage comes from `checkedSQLiteStorage`,
    /// the constructor `run()` uses for a SQLite record.
    static func makeEstate(in directory: URL, stamp: EstateFormatVersion?) async throws -> URL {
        let url = directory.appendingPathComponent("estate.sqlite")
        let storage = try await AriaMCPMain.checkedSQLiteStorage(databaseURL: url, encryption: .plaintext, frozen: false).storage
        do {
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: stampTime)
            if let stamp {
                try await EstateFormatStore(storage: storage).stamp(stamp, now: stampTime)
            }
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
        return url
    }

    static func snapshot(in directory: URL) throws -> Snapshot {
        Snapshot(
            main: try bytes(at: directory.appendingPathComponent("estate.sqlite")),
            wal: try bytes(at: directory.appendingPathComponent("estate.sqlite-wal")))
    }

    static func bytes(at url: URL) throws -> Data {
        guard FileManager.default.fileExists(atPath: url.path) else { return Data() }
        return try Data(contentsOf: url)
    }

    static func executeKeepingWAL(_ sql: String, at url: URL) throws {
        let walURL = URL(fileURLWithPath: url.path + "-wal")
        var handle: OpaquePointer?
        defer { if let handle { sqlite3_close(handle) } }
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK)
        try #require(sqlite3_exec(handle, sql, nil, nil, nil) == SQLITE_OK)
        let main = try Data(contentsOf: url)
        let wal = try bytes(at: walURL)
        try #require(sqlite3_close(handle) == SQLITE_OK)
        handle = nil
        if !wal.isEmpty {
            try main.write(to: url)
            try wal.write(to: walURL)
        }
    }

    /// The failure text for a changed estate: the byte counts before and after,
    /// so a red run shows how much a refused open wrote.
    static func changeMessage(before: Snapshot, after: Snapshot) -> String {
        "estate files changed: estate.sqlite \(before.main.count) -> \(after.main.count) bytes, "
            + "estate.sqlite-wal \(before.wal.count) -> \(after.wal.count) bytes"
    }
}
