// SQLiteBackend+MergeShard.swift
//
// The actor-isolated shard merge bracket on SQLiteBackend.

import EstateEncryption
import Foundation
import PersistenceKit

extension SQLiteBackend {
    /// Actor-isolated shard merge — see `SQLiteStorage.mergeShard`. The
    /// bracket is attach → cipher check (keyed only) → BEGIN IMMEDIATE → copy
    /// → COMMIT → DETACH (detach always runs). The merge owns that transaction,
    /// so it is refused inside the caller's own (see `SQLiteStorage.mergeShard`).
    /// An orphaned shard path (`<url>.pre-encryption` present, with `url` absent or a
    /// zero-length regular file) is refused before the ATTACH: an ATTACH at an
    /// absent path creates the shard file, and one at a zero-length file opens it
    /// as an empty shard (R-93).
    func mergeShard(url: URL, copySQL: [String], keyHex: String?) throws {
        guard !inTransaction else {
            throw StorageError.backendError(
                underlying: "mergeShard cannot run inside a transaction: it opens its own, and a shard attached inside one cannot be detached")
        }
        // The key is interpolated as the raw-key literal (a BOUND key
        // parameter would take SQLCipher's passphrase-KDF path and derive a
        // DIFFERENT key), so it is checked first: a key that is not 64 ASCII
        // hex bytes is refused here, never attached as plaintext in its place.
        // The shard path is bound, never interpolated.
        let keyedLiteral = try SQLCipherRawKey.literal(forKeyHex: keyHex)
        let keyLiteral: String
        if let literal = keyedLiteral {
            keyLiteral = literal
        } else {
            // No key (nil or empty). KEY '' bypasses the SQLCipher attachFunc null-key heuristic
            // (sqlite3.c:131181): on the SQLITE_NULL branch, if the main
            // database has reserve>0, sqlcipherCodecAttach fires even for a
            // plaintext attachment. KEY '' routes to the SQLITE_TEXT/BLOB
            // branch where nKey=0 causes sqlcipherCodecAttach to be skipped
            // (sqlite3.c:131171: `if(nKey && zKey)`), regardless of reserve.
            // Explicit empty string declares plaintext intent unambiguously.
            keyLiteral = "''"
        }
        // R-93: the ATTACH creates the shard file when the path is absent, and opens
        // a zero-length one as an empty shard, so an orphaned shard path is refused
        // before it runs. The refusal leaves nothing attached.
        try SQLiteConnection.refusePreEncryptionOrphan(at: url)
        let attach = try connection.prepare("ATTACH DATABASE ?1 AS shard KEY \(keyLiteral)")
        defer { attach.finalize() }
        try attach.bind(.text(url.path), at: 1)
        _ = try attach.step()
        defer { try? connection.exec("DETACH DATABASE shard") }
        if keyedLiteral != nil {
            guard let db = connection.handle else {
                throw StorageError.backendError(underlying: "connection closed")
            }
            do {
                try EstateEncryptionMigrator.requireCipherActive(db, schema: "shard")
            } catch {
                throw StorageError.backendError(underlying: String(describing: error))
            }
        }
        try connection.exec("BEGIN IMMEDIATE")
        do {
            for sql in copySQL {
                try connection.exec(sql)
            }
            try connection.exec("COMMIT")
        } catch {
            try? connection.exec("ROLLBACK")
            throw error
        }
    }
}
