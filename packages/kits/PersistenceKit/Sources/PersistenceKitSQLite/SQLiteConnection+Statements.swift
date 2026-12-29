// SQLiteConnection+Statements.swift
//
// Preparing statements and the per-connection statement cache.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

extension SQLiteConnection {
    // MARK: - Prepared statements

    private static let statementCacheCapacity = 128

    package func prepare(_ sql: String) throws -> SQLiteStatement {
        guard let handle else { throw StorageError.backendError(underlying: "connection closed") }
        var stmt: OpaquePointer? = nil
        let rc = sqlite3_prepare_v2(handle, sql, -1, &stmt, nil)
        guard rc == SQLITE_OK, let stmt else {
            let msg = String(cString: sqlite3_errmsg(handle))
            sqlite3_finalize(stmt)
            throw StorageError.backendError(underlying: "prepare(\(sql)): \(msg)")
        }
        return SQLiteStatement(stmt: stmt, connection: self)
    }

    /// Cached variant of `prepare`. Returns a reusable statement for `sql`,
    /// reset + bindings cleared, parsing it only on first use. The returned
    /// statement's `finalize()` RETURNS it to the cache (reset) instead of
    /// destroying it, so existing `defer { stmt.finalize() }` call sites work
    /// unchanged. Never hold a cached statement across an await/suspension —
    /// the storage actor serializes callers, so per-call scope is safe.
    func prepareCached(_ sql: String) throws -> SQLiteStatement {
        // CHECKOUT semantics: the statement is REMOVED from
        // the cache while in use and returned by its finalize(). A reentrant
        // call with the same SQL therefore misses the (empty) slot and prepares
        // a fresh statement rather than clobbering the in-flight one mid-step.
        if let cached = statementCache.removeValue(forKey: sql), cached.stmt != nil {
            cached.resetForReuse()
            return cached
        }
        let stmt = try prepare(sql)
        stmt.isCached = true
        stmt.cacheKey = sql
        return stmt
    }

    /// Return a checked-out cached statement to the cache (called by the
    /// statement's `finalize()`). At capacity the whole cache is destroyed and
    /// rebuilt — crude but O(1) amortized; the estate schema's statement variety
    /// sits far below the cap. A same-key statement already back in the slot
    /// (reentrant duplicate) destroys the returner instead.
    func returnToCache(_ stmt: SQLiteStatement) {
        guard let key = stmt.cacheKey, stmt.stmt != nil else { return }
        if statementCache[key] != nil {
            stmt.destroy()
            return
        }
        if statementCache.count >= Self.statementCacheCapacity {
            for (_, s) in statementCache { s.destroy() }
            statementCache.removeAll()
        }
        stmt.resetForReuse()
        statementCache[key] = stmt
    }

    var lastErrorMessage: String {
        guard let handle else { return "(closed)" }
        return String(cString: sqlite3_errmsg(handle))
    }
}
