// SQLiteBackend+NormalizeGeometry.swift
//
// The geometry-normalization repair sequence on SQLiteBackend.
// Over 150 lines: one repair function plus its logger and header-reading helper.

import Foundation
import MootProductIdentity
import SQLCipher
import PersistenceKit
import OSLog

// MARK: - SQLiteBackend: geometry normalization

extension SQLiteBackend {

    private static let logger = Logger(
        subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKitSQLite")

    /// Detect and repair foreign SQLite geometry (nonzero reserved-bytes-per-page).
    ///
    /// The SQLCipher `attachFunc` heuristic (sqlite3.c `sqlcipherCodecAttach`)
    /// inspects `sqlite3BtreeGetRequestedReserve(db->aDb[0].pBt)`: when the main
    /// database has nonzero reserve bytes (file header byte 20 ≠ 0, as set by
    /// Apple's SEE-provisioned `/usr/bin/sqlite3` for per-page IVs), it calls
    /// `sqlcipherCodecAttach(nKey=0)` even for keyless ATTACHes. This fails with
    /// SQLITE_ERROR "unable to open database", blocking VACUUM and all maintenance.
    ///
    /// Repair sequence (V3 chain, proven):
    ///   1. WAL checkpoint (TRUNCATE) — consolidate all data in the main file.
    ///   2. Create the sibling at `<url>.geo_normalize_tmp.sqlite3` explicitly with
    ///      0600 permissions, before the ATTACH. SQLite's ATTACH would otherwise
    ///      create it at 0644 (SQLITE_DEFAULT_FILE_PERMISSIONS adjusted by umask —
    ///      sqlite3.c:40464), leaving a full plaintext copy world-readable until the
    ///      0600 pass in reopenAfterGeometrySwap. The pre-created empty file is a
    ///      valid SQLite database target: ATTACH opens it in place.
    ///   3. `ATTACH '<sibling>' AS heal KEY '';` — the empty-string KEY sets nKey=0
    ///      at the application layer, bypassing the heuristic that fires for codec
    ///      nKey=0 on the already-decoded main schema.
    ///   4. `SELECT sqlcipher_export('heal');` — copy all content to the sibling.
    ///   5. `DETACH heal;`
    ///   6. Verify sibling header byte 20 == 0.
    ///   7. Atomic `rename()` — replace the original file with the sibling.
    ///   8. Reopen the connection on the normalized file.
    ///   9. Remove any stale -wal/-shm sidecars from the pre-swap path.
    ///
    /// Mode-3 (fullDatabase) estates are skipped: SQLCipher manages their reserve
    /// bytes for per-page authentication; normalizing them would corrupt the estate.
    ///
    /// An admitted storage that is not yet activated is refused with `backendError`
    /// first, before any check: the repair checkpoints, swaps the file and reopens
    /// it in WAL.
    func normalizeGeometry() throws -> GeometryNormalizationReport {
        try refuseWriteBeforeActivation(operation: "normalizeGeometry()")
        // Skip encrypted estates — their reserve bytes belong to SQLCipher.
        guard encryptionConfig.mode != .fullDatabase else {
            return .noOp()
        }

        // Date() is used here solely for wall-clock reporting (durationSeconds in the
        // returned report). No deterministic logic branches on this value — the rule
        // "pass now as a parameter" applies to engine decisions, not performance logging.
        let started = Date()
        let reserve = Self.readReserveBytes(at: connection.url)
        guard reserve != 0 else {
            // Already at reserve=0 — nothing to do.
            return .noOp()
        }

        Self.logger.info(
            "geometry normalization: reserve=\(reserve) at \(self.connection.url.lastPathComponent, privacy: .private) — starting repair")

        // Step 1: checkpoint WAL so all committed pages are in the main file.
        try connection.exec("PRAGMA wal_checkpoint(TRUNCATE);")

        // Step 2: derive sibling path; remove any stale sibling from a prior interrupted run.
        let siblingURL = connection.url
            .deletingLastPathComponent()
            .appendingPathComponent(
                connection.url.deletingPathExtension().lastPathComponent
                + ".geo_normalize_tmp.sqlite3"
            )
        try? FileManager.default.removeItem(at: siblingURL)

        // Create the sibling explicitly at owner-only permissions.
        // ATTACH would otherwise create the file at SQLITE_DEFAULT_FILE_PERMISSIONS
        // (0644 adjusted by umask — sqlite3.c:40464). Creating it here ensures
        // the file is never readable by another OS user at any point in its life.
        // An empty file is a valid SQLite database target: ATTACH opens it in place.
        let siblingCreated = FileManager.default.createFile(
            atPath: siblingURL.path, contents: nil,
            attributes: [.posixPermissions: 0o600])
        guard siblingCreated else {
            throw StorageError.backendError(
                underlying: "geometry normalization: could not create sibling at 0600")
        }
        // Notify any test hook registered to observe the sibling in this window.
        _geometryNormalizationTestHookAfterSiblingCreation?(siblingURL)

        // Step 3-5: export through the empty-key ATTACH escape hatch.
        // KEY '' (empty string) sets nKey=0 at the application layer. This is
        // distinct from the codec path that fires when the main database has
        // nonzero reserve: the codec path is rejected; the application-layer empty
        // key is accepted and creates a standard plaintext ATTACH.
        // On any failure in this block the sibling is removed — it was created by
        // us and must not be left behind if the export or verification fails.
        let siblingSQL = SQLQuoting.stringLiteral(siblingURL.path)
        do {
            try connection.exec("ATTACH \(siblingSQL) AS heal KEY '';")
            try connection.exec("SELECT sqlcipher_export('heal');")
            try connection.exec("DETACH heal;")

            // Step 6: verify the sibling has reserve=0.
            let siblingReserve = Self.readReserveBytes(at: siblingURL)
            guard siblingReserve == 0 else {
                throw StorageError.backendError(
                    underlying: "geometry normalization: sibling has unexpected reserve=\(siblingReserve)")
            }
        } catch {
            try? FileManager.default.removeItem(at: siblingURL)
            throw error
        }

        // Step 7: close the connection before the atomic rename.
        // After close(), handle == nil. From this point any error is fatal to the
        // estate's connection; best-effort recovery below.
        connection.close()

        // Atomic rename: replaces the original (reserve=12) with the sibling (reserve=0).
        // POSIX rename() is atomic on the same filesystem — safe against crash halfway.
        let renameRC = rename(siblingURL.path, connection.url.path)
        guard renameRC == 0 else {
            let err = errno
            // Best-effort: try to restore the sibling to the original path.
            // If that also fails, remove the sibling so no stale copy remains.
            do {
                try FileManager.default.moveItem(at: siblingURL, to: connection.url)
            } catch {
                try? FileManager.default.removeItem(at: siblingURL)
            }
            throw StorageError.backendError(
                underlying: "geometry normalization: rename errno=\(err)")
        }

        // Step 8: reopen the connection on the normalized file.
        try connection.reopenAfterGeometrySwap()

        // Step 9: remove stale WAL and SHM files from the original path.
        // These sidecars belong to the pre-swap connection and are now orphaned.
        for suffix in ["-wal", "-shm"] {
            try? FileManager.default.removeItem(atPath: connection.url.path + suffix)
        }

        let elapsed = Date().timeIntervalSince(started) // reporting-only; see comment at `started`
        Self.logger.info(
            "geometry normalization: complete in \(String(format: "%.3f", elapsed))s for \(self.connection.url.lastPathComponent, privacy: .private)")

        return GeometryNormalizationReport(
            normalized: true,
            reserveBytesBefore: reserve,
            durationSeconds: elapsed)
    }

    /// Read the SQLite 3 file-header reserved-bytes-per-page field (byte 20).
    /// Returns 0 when the file is absent, too short, or unreadable — treating
    /// any unreadable estate as already-normalized (safe: VACUUM will surface the
    /// real error when it runs).
    private static func readReserveBytes(at url: URL) -> Int {
        guard let data = try? Data(contentsOf: url, options: .mappedIfSafe),
              data.count >= 100 else {
            return 0
        }
        // SQLite file format 3 §1.3.8: offset 20 = "Reserved space per page."
        // Valid range 0–255. Apple's SEE sqlite3 sets this to 12 for per-page IVs.
        return Int(data[20])
    }
}
