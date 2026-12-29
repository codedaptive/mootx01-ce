// SQLiteConnection+Exec.swift
//
// Transaction state, WAL size constants and direct exec.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

extension SQLiteConnection {
    // MARK: - Transaction state

    /// True when the connection has no open transaction (SQLite's autocommit
    /// mode). After a full disk, an I/O error or an out-of-memory error inside
    /// a transaction SQLite can roll the whole transaction back by itself; this
    /// turns true at that moment, while the backend still believes the
    /// transaction is open. A closed connection reports true.
    var isAutocommit: Bool {
        guard let handle else { return true }
        return sqlite3_get_autocommit(handle) != 0
    }

    // MARK: - Direct exec

    /// SQLite's default automatic-checkpoint threshold, in WAL pages. Set at
    /// open, and restored when a bulk-write bracket
    /// (`SQLiteStorage.withBulkWrites`) ends.
    static let walAutocheckpointPages = 1000

    /// `journal_size_limit`, in bytes (64 MiB): the size SQLite truncates the WAL
    /// file back to when the first write after a checkpoint restarts the log and
    /// commits (a transaction larger than the limit keeps its own size). The
    /// automatic checkpoint is passive and never shrinks the file, so without a
    /// limit the file stays at its high-water size (4.5 GB measured after a burst).
    /// 64 MiB is 16x the resting log (`walAutocheckpointPages`, about 4 MB at 4 KB
    /// pages), so an ordinary checkpoint cycle never truncates and regrows the
    /// file. The cost: an idle log can hold up to 64 MiB of disk, and a bulk pass
    /// at its 128 MB bound (`bulkWriteWALPages`) is cut back to 64 MiB at each
    /// restart. The Rust twin is `JOURNAL_SIZE_LIMIT_BYTES`, with the same value.
    static let journalSizeLimitBytes = 67_108_864

    /// The automatic-checkpoint threshold, in WAL pages, of a bulk-write
    /// bracket opened with no deferred-checkpoint bracket around it: about
    /// 128 MB at 4 KB pages. A bulk pass commits many large transactions; at
    /// the default 1000 each would pay a checkpoint, and with no checkpoint
    /// until the end the log would hold the whole pass (a basis retrain's
    /// re-embed writes about 10 KB of WAL per drawer: 1 GB at 100,000
    /// drawers, tens of GB at a million). At this bound SQLite checkpoints
    /// once per 128 MB and the next write restarts the log, so the file stays
    /// within the bound plus one transaction.
    static let bulkWriteWALPages = 32_768

    package func exec(_ sql: String) throws {
        guard let handle else { throw StorageError.backendError(underlying: "connection closed") }
        var errMsg: UnsafeMutablePointer<CChar>? = nil
        let rc = sqlite3_exec(handle, sql, nil, nil, &errMsg)
        if rc != SQLITE_OK {
            let msg = errMsg.map { String(cString: $0) } ?? "exec failed"
            if let errMsg { sqlite3_free(errMsg) }
            throw StorageError.backendError(underlying: "exec(\(sql)): \(msg)")
        }
    }
}
