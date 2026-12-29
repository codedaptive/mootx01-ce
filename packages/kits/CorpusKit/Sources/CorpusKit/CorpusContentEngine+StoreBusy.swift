// CorpusContentEngine+StoreBusy.swift
// Classifies a transient SQLite busy or locked error.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// True when `error` is SQLite telling the caller the file is momentarily
    /// held by another connection (SQLITE_BUSY, or SQLITE_LOCKED from a
    /// checkpointer or shared-cache holder) rather than reporting anything
    /// wrong with the work itself. Such an error clears on its own, so a queued
    /// job that met one is retried later instead of failed.
    ///
    /// The storage layer surfaces SQLite failures as text
    /// (`StorageError.backendError(underlying:)` carrying `sqlite3_errmsg`),
    /// so the message is the only signal: "database is locked" for BUSY and
    /// "database table is locked" for LOCKED. The description of the whole
    /// error is searched so a wrapper (`CorpusKitError.storeUnavailable`, a
    /// transaction error) does not hide the text.
    static func isStoreBusy(_ error: any Error) -> Bool {
        let text = String(describing: error)
        return text.contains("database is locked")
            || text.contains("database table is locked")
    }
}
