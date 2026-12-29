// PostgreSQLBlobStore.swift
//
// BlobStore implementation for PostgreSQL.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

// MARK: - BlobStore

final class PostgreSQLBlobStore: BlobStore, Sendable {
    let backend: PostgreSQLBackend
    let txn: PostgreSQLTransactionContext?

    init(backend: PostgreSQLBackend, txn: PostgreSQLTransactionContext? = nil) {
        self.backend = backend
        self.txn = txn
    }

    private func withConnection<T: Sendable>(_ block: @Sendable (PostgresConnection) async throws -> T) async throws -> T {
        // Inside a transaction: its own connection, under its B-2c state.
        if let txn { return try await txn.run(block) }
        let conn = try await backend.pool.acquire()
        // Structured release: release in both paths BEFORE returning
        // so the pool never has a connection in limbo from a detached Task.
        do {
            let result = try await block(conn)
            await backend.pool.release(conn)
            return result
        } catch {
            await backend.pool.release(conn)
            throw error
        }
    }

    func put(key: BlobKey, bytes: Data) async throws {
        try await withConnection { conn in
            try await conn.executeDrained("""
                INSERT INTO "_storagekit_blobs" ("key", "data") VALUES ($1, $2)
                ON CONFLICT ("key") DO UPDATE SET "data" = EXCLUDED."data"
                """, bindings: [.text(key), .blob(bytes)], logger: Logger(label: "pg.blob.put"))
            backend.record(.blob(BlobChange(key: key, event: .put, bytes: bytes)), transaction: txn)
        }
    }

    func get(key: BlobKey) async throws -> Data? {
        try await withConnection { conn in
            let rows = try await conn.executeParameterized(
                "SELECT \"data\" FROM \"_storagekit_blobs\" WHERE \"key\" = $1",
                bindings: [.text(key)],
                logger: Logger(label: "pg.blob.get")
            )
            // A stored blob that does not decode raises (PERSISTENCEKIT_SPEC
            // I-3a); an absent row or a SQL NULL reads as nil.
            for try await row in rows {
                let access = row.makeRandomAccess()
                do {
                    // PostgresNIO takes any server type as bytes; the blob
                    // column is BYTEA.
                    guard access["data"].dataType == .bytea else { throw StorageError.corruptStoredValue(
                        table: "_storagekit_blobs", column: "data", storedText: "postgres read failed: blob is not BYTEA") }
                    guard let b = try access["data"].decode(ByteBuffer?.self, context: .default) else { return nil }
                    return Data(buffer: b)
                } catch let error as StorageError {
                    throw error
                } catch {
                    throw StorageError.corruptStoredValue(table: "_storagekit_blobs", column: "data",
                                                          storedText: "postgres read failed: blob does not decode")
                }
            }
            return nil
        }
    }

    func delete(key: BlobKey) async throws {
        try await withConnection { conn in
            try await conn.executeDrained(
                "DELETE FROM \"_storagekit_blobs\" WHERE \"key\" = $1",
                bindings: [.text(key)],
                logger: Logger(label: "pg.blob.delete")
            )
            backend.record(.blob(BlobChange(key: key, event: .delete, bytes: nil)), transaction: txn)
        }
    }

    func exists(key: BlobKey) async throws -> Bool {
        return try await get(key: key) != nil
    }

    func size(key: BlobKey) async throws -> Int? {
        return try await get(key: key)?.count
    }

    func listKeys() async throws -> [BlobKey] {
        try await withConnection { conn in
            let rows = try await conn.executeParameterized(
                "SELECT \"key\" FROM \"_storagekit_blobs\"",
                bindings: [],
                logger: Logger(label: "pg.blob.listkeys")
            )
            var keys: [BlobKey] = []
            // A key that does not decode raises rather than dropping the blob
            // from the listing (PERSISTENCEKIT_SPEC I-3a). `key` is the primary
            // key, so it is never NULL.
            for try await row in rows {
                let access = row.makeRandomAccess()
                guard case .text(let key) = try decodeCell(access["key"], type: .text,
                                                           table: "_storagekit_blobs", column: "key") else {
                    throw StorageError.corruptStoredValue(table: "_storagekit_blobs", column: "key",
                                                          storedText: "postgres read failed: key is NULL")
                }
                keys.append(key)
            }
            return keys
        }
    }
}

extension PostgreSQLBackend {
    package static func ensureBlobTable(_ conn: PostgresConnection) async throws {
        try await conn.executeSimple("""
            CREATE TABLE IF NOT EXISTS "_storagekit_blobs" (
              "key" TEXT PRIMARY KEY,
              "data" BYTEA NOT NULL
            )
            """, logger: Logger(label: "pg.blob"))
    }
}
