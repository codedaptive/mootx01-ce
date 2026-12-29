// SQLiteBackend+Blobs.swift
//
// The backend's blob operations.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // MARK: - Blob operations

    func putBlob(_ key: BlobKey, bytes: Data) throws {
        let stmt = try connection.prepare("""
            INSERT INTO "_storagekit_blobs" ("key", "bytes") VALUES (?, ?)
            ON CONFLICT("key") DO UPDATE SET "bytes" = excluded.bytes
            """)
        defer { stmt.finalize() }
        try stmt.bind(.text(key), at: 1)
        try stmt.bind(.blob(bytes), at: 2)
        _ = try stmt.step()
        // Inside a transaction the notification is buffered until COMMIT and
        // discarded on ROLLBACK, so replication never sees
        // a blob that is rolled back.
        notifyBlobChange(BlobChange(key: key, event: .put, bytes: bytes))
    }

    func getBlob(_ key: BlobKey) throws -> Data? {
        let stmt = try connection.prepare("SELECT \"bytes\" FROM \"_storagekit_blobs\" WHERE \"key\" = ?")
        defer { stmt.finalize() }
        try stmt.bind(.text(key), at: 1)
        guard try stmt.step() else { return nil }
        return stmt.columnBlob(0)
    }

    func deleteBlob(_ key: BlobKey) throws {
        let stmt = try connection.prepare("DELETE FROM \"_storagekit_blobs\" WHERE \"key\" = ?")
        defer { stmt.finalize() }
        try stmt.bind(.text(key), at: 1)
        _ = try stmt.step()
        // Buffered inside a transaction, as on the put path.
        notifyBlobChange(BlobChange(key: key, event: .delete, bytes: nil))
    }

    func blobExists(_ key: BlobKey) throws -> Bool {
        let stmt = try connection.prepare("SELECT 1 FROM \"_storagekit_blobs\" WHERE \"key\" = ?")
        defer { stmt.finalize() }
        try stmt.bind(.text(key), at: 1)
        return try stmt.step()
    }

    func blobSize(_ key: BlobKey) throws -> Int? {
        let stmt = try connection.prepare("SELECT length(\"bytes\") FROM \"_storagekit_blobs\" WHERE \"key\" = ?")
        defer { stmt.finalize() }
        try stmt.bind(.text(key), at: 1)
        guard try stmt.step() else { return nil }
        return Int(stmt.columnInt64(0))
    }

    func listBlobKeys() throws -> [BlobKey] {
        let stmt = try connection.prepare("SELECT \"key\" FROM \"_storagekit_blobs\"")
        defer { stmt.finalize() }
        var keys: [BlobKey] = []
        while try stmt.step() {
            if let key = stmt.columnText(0) {
                keys.append(key)
            }
        }
        return keys
    }
}
