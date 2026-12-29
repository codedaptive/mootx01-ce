// CommunitySourceEstateAccess+WAL.swift
// SourceEstateAccess WAL steps: the truncating checkpoint and the file-level proof the WAL is empty.

import Foundation
import MootProductIdentity
import OSLog
import SQLCipher
import MootDaemonProvider

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.SourceEstateAccess")

extension CommunitySourceEstateAccess {

    /// Run `PRAGMA wal_checkpoint(TRUNCATE)`.
    ///
    /// Folds all WAL frames into the main database file and truncates the WAL
    /// file to zero bytes. Requires the exclusive connection from `openExclusive`.
    ///
    /// The returned `log` and `checkpointed` values from `sqlite3_wal_checkpoint_v2`
    /// are logged at debug level; a non-OK result code throws.
    public func checkpointTruncate() async throws {
        let h = try requireOpen()
        var walFrameCount: Int32 = 0
        var checkpointedFrames: Int32 = 0
        // SQLITE_CHECKPOINT_TRUNCATE: checkpoint all frames, then truncate the
        // WAL file to zero bytes. Requires that no other reader is open — the
        // exclusive lock from openExclusive ensures this.
        let rc = sqlite3_wal_checkpoint_v2(
            h, nil, SQLITE_CHECKPOINT_TRUNCATE, &walFrameCount, &checkpointedFrames
        )
        guard rc == SQLITE_OK else {
            let msg = String(cString: sqlite3_errmsg(h))
            throw CommunityDaemonError.sqliteError(rc, "PRAGMA wal_checkpoint(TRUNCATE): \(msg)")
        }
        log.debug(
            "checkpoint TRUNCATE: walFrames=\(walFrameCount) checkpointed=\(checkpointedFrames) file=\(self.estateURL.lastPathComponent)"
        )
    }

    /// Positive proof the WAL is empty: the WAL file must be absent or zero bytes.
    ///
    /// Absence of an error is NOT proof of emptiness.
    /// This method explicitly stats the WAL file and fails if it has content.
    ///
    /// A missing WAL file is the expected state after a successful TRUNCATE
    /// checkpoint on an exclusive connection.
    public func verifyEmptyWAL() async throws {
        let walURL = URL(fileURLWithPath: estateURL.path + "-wal")

        let attrs: [FileAttributeKey: Any]
        do {
            attrs = try FileManager.default.attributesOfItem(atPath: walURL.path)
        } catch {
            // WAL file absent: this is the expected success state after TRUNCATE.
            return
        }

        let size = (attrs[.size] as? Int) ?? 0
        guard size == 0 else {
            // Non-empty WAL: the checkpoint did not drain all frames, or the
            // WAL was written by another connection after the checkpoint.
            throw CommunityDaemonError.walNotEmpty(walURL, size)
        }
    }
}
