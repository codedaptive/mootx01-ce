// SQLiteStatement.swift
//
// A prepared sqlite3 statement and its finalize, reuse and destroy paths.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

package final class SQLiteStatement {
    var stmt: OpaquePointer?
    weak var connection: SQLiteConnection?
    /// True when this statement belongs to the connection's statement cache.
    /// `finalize()` on a cached statement RETURNS it to the cache (reset for
    /// reuse) instead of destroying it, so call sites keep their
    /// `defer { stmt.finalize() }` shape whether the statement came from
    /// `prepare` or `prepareCached`.
    var isCached = false
    /// The cache key (the SQL text) for a cached statement — used by
    /// `SQLiteConnection.returnToCache` on finalize.
    var cacheKey: String?

    init(stmt: OpaquePointer, connection: SQLiteConnection) {
        self.stmt = stmt
        self.connection = connection
    }

    deinit { if let stmt { sqlite3_finalize(stmt) } }

    package func finalize() {
        if isCached {
            // Return to the cache (or destroy if the connection is gone).
            if let connection {
                connection.returnToCache(self)
            } else {
                destroy()
            }
            return
        }
        if let stmt { sqlite3_finalize(stmt) }
        stmt = nil
    }

    /// Reset execution state + clear bindings so the compiled statement can be
    /// re-executed with fresh binds (the cache-reuse path).
    func resetForReuse() {
        guard let stmt else { return }
        sqlite3_reset(stmt)
        sqlite3_clear_bindings(stmt)
    }

    /// Destroy the underlying sqlite3_stmt unconditionally — used by the cache
    /// on eviction and at connection close (a cached statement's `finalize()`
    /// deliberately does not destroy).
    func destroy() {
        if let stmt { sqlite3_finalize(stmt) }
        stmt = nil
    }
}
