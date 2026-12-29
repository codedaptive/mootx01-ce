// SQLiteShard — the EXT-4 shard-write primitive; the keyed merge is
// `SQLiteStorage.mergeShard` (SQLiteStorage+MergeShard.swift).
//
// Ingest best-practices §8 EXT-4: parallel bulk-import workers each write
// their slice's rows into a PRIVATE shard SQLite file; the single writer then
// merges each shard into the estate with one `ATTACH ... KEY` +
// `INSERT ... SELECT ... ORDER BY` per table — SQLite copies the rows
// internally (no per-row statement/bind from app code), and key-ordered
// arrival gives the destination b-tree append-locality (fewer page writes and
// SQLCipher page-crypto ops than random-order per-row upserts).
//
// KEY DISCIPLINE (the reason this lives in the kit, not app code): the shard
// is encrypted with the SAME full-database key as the estate, applied from the
// estate's `EstateConfiguration` at open — the key never crosses the kit
// boundary. The writer `SqliteShard`, keyed the same way, and the
// merge `Storage::merge_shard` (SqliteStorage).

import EstateEncryption
import Foundation
import PersistenceKit

/// A parallel worker's private shard database: create → exec DDL → bulk
/// insert (one transaction, prepared statement, caller pre-sorts rows for
/// b-tree append order) → close. Single-use with EXCLUSIVE-create semantics:
/// init THROWS if a file already exists at `url` rather than deleting or
/// reusing it (codex b92be5bc — remove-and-open let a concurrent import's live
/// shard be destroyed/replaced at a predictable path). Shard names carry the
/// estate's db stem, so a collision means a concurrent import of the SAME
/// estate — a caller bug (the import drain lease serializes those) that must
/// surface loudly. Stale shards from a CRASHED prior import are swept by the
/// importer at entry (safe under the lease), not here.
public final class SQLiteShard {
    let connection: SQLiteConnection
    public let url: URL

    /// Open a fresh shard at `url`, keyed with the estate configuration's
    /// full-database key (no-op for unencrypted estates). Throws if a file
    /// already exists at `url` (exclusive create — see the type comment), and
    /// throws `invalidConfiguration` without claiming the name when the
    /// configured key is not 32 bytes (`SQLCipherRawKey`). An orphaned shard
    /// name (`<url>.pre-encryption` present, with `url` absent or a zero-length
    /// regular file) is refused before the name is claimed, with the guard's
    /// text (R-93). A keyed shard is refused with `backendError` before any
    /// page is written if its cipher is inactive or its status query fails.
    public init(url: URL, configuration: EstateConfiguration) throws {
        // The key is read, and refused when malformed, before the name is
        // claimed, so a refused shard leaves no file behind.
        let keyHex = try configuration.encryptionConfig.fullDatabaseKeyHex
        // R-93: refuse an orphaned shard name before the exclusive create below
        // claims it. A refusal leaves the path unclaimed (ESTATEENCRYPTION_SPEC § 4.1).
        try SQLiteConnection.refusePreEncryptionOrphan(at: url)
        // Claim the name atomically (.withoutOverwriting = O_EXCL). SQLite
        // treats the resulting zero-byte file as a fresh database.
        try Data().write(to: url, options: .withoutOverwriting)
        self.url = url
        self.connection = try SQLiteConnection(
            url: url, busyTimeout: 5, keyHex: keyHex,
            cacheSize: configuration.sqliteCacheSize, tempStore: configuration.sqliteTempStore,
            synchronous: configuration.sqliteSynchronous)
    }

    /// Execute shard DDL (CREATE TABLE ...).
    public func exec(_ sql: String) throws {
        try connection.exec(sql)
    }

    /// Bulk-insert rows into a shard table: ONE transaction, one prepared
    /// statement re-bound per row. Callers pre-sort rows by the table's
    /// primary key so the shard b-tree builds in append order.
    public func insert(table: String, columns: [String], rows: [[TypedValue]]) throws {
        guard !rows.isEmpty else { return }
        try validateSQLIdentifier(table)
        for c in columns { try validateSQLIdentifier(c) }
        let cols = columns.map { "\"\($0)\"" }.joined(separator: ", ")
        let ph = Array(repeating: "?", count: columns.count).joined(separator: ", ")
        try connection.exec("BEGIN IMMEDIATE")
        do {
            let stmt = try connection.prepare(
                "INSERT OR REPLACE INTO \(SQLQuoting.identifier(table)) (\(cols)) VALUES (\(ph))")
            defer { stmt.finalize() }
            for row in rows {
                stmt.resetForReuse()
                for (i, v) in row.enumerated() {
                    try stmt.bind(v, at: Int32(i + 1))
                }
                _ = try stmt.step()
            }
            try connection.exec("COMMIT")
        } catch {
            try? connection.exec("ROLLBACK")
            throw error
        }
    }

    /// Close the shard connection (call after the last insert, before merge).
    public func close() {
        connection.close()
    }

    /// Best-effort removal of a merged (or abandoned) shard file and its
    /// WAL/SHM sidecars.
    public static func removeFile(at url: URL) {
        try? FileManager.default.removeItem(at: url)
        try? FileManager.default.removeItem(at: URL(fileURLWithPath: url.path + "-wal"))
        try? FileManager.default.removeItem(at: URL(fileURLWithPath: url.path + "-shm"))
    }
}
