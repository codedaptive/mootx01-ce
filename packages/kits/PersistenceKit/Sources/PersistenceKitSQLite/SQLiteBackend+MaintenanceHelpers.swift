// SQLiteBackend+MaintenanceHelpers.swift
//
// The backend's maintenance helpers.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // MARK: maintenance helpers

    /// SQ-01: create the `VACUUM INTO` destination as an EMPTY owner-only
    /// (0600) file before SQLite opens it.
    ///
    /// SQLite creates a `VACUUM INTO` destination with its default creation
    /// mode — 0644, world-readable. On an unencrypted estate the compacted
    /// copy is plaintext, so for the whole write window any local user could
    /// read it; a chmod after creation would leave that race open. Instead
    /// the destination is pre-created empty with `posixPermissions: 0o600`:
    /// POSIX `open(2)` applies its mode argument only when it CREATES a file,
    /// so SQLite's subsequent open preserves the 0600 mode — the copy is
    /// owner-only at every instant of its existence. `VACUUM INTO` accepts an
    /// existing destination as long as it is empty (the vendored sqlite3.c
    /// rejects only `sz>0` in `sqlite3RunVacuum`), and journal/WAL siblings
    /// SQLite creates next to a database inherit the main file's mode
    /// (os_unix.c), so the whole temp family is owner-only too. The atomic
    /// swap (`.usingNewMetadataOnly`) then carries this 0600 mode onto the
    /// estate path, and `reopen()` re-asserts 0600 as defence-in-depth.
    ///
    /// `static` (not instance) so the mechanism is directly testable without
    /// entering the actor: `StorageMaintenanceTests` pins both the mode and
    /// the empty-destination acceptance.
    static func createOwnerOnlyVacuumDestination(at url: URL) throws {
        guard FileManager.default.createFile(
            atPath: url.path,
            contents: nil,
            attributes: [.posixPermissions: 0o600])
        else {
            throw StorageMaintenanceError.backendFailure(
                reason: "could not pre-create owner-only VACUUM destination "
                    + "at \(url.lastPathComponent)")
        }
    }

    func pragmaInt64(_ name: String) throws -> Int64 {
        let stmt = try connection.prepare("PRAGMA \(name)")
        defer { stmt.finalize() }
        return try stmt.step() ? stmt.columnInt64(0) : 0
    }

    func dbFileBytes() -> Int64 {
        (try? FileManager.default.attributesOfItem(atPath: connection.url.path)[.size] as? Int64)
            .flatMap { $0 } ?? 0
    }

    func walFileBytes() -> Int64 {
        (try? FileManager.default.attributesOfItem(atPath: connection.url.path + "-wal")[.size] as? Int64)
            .flatMap { $0 } ?? 0
    }

    func volumeAvailableBytes() -> Int64? {
        guard let dir = Self.volumeDirectory(forDatabaseAt: connection.url.path) else { return nil }
        guard let values = try? URL(fileURLWithPath: dir, isDirectory: true).resourceValues(
            forKeys: [.volumeAvailableCapacityForImportantUsageKey]),
            let capacity = values.volumeAvailableCapacityForImportantUsage
        else { return nil }
        return capacity
    }
}
