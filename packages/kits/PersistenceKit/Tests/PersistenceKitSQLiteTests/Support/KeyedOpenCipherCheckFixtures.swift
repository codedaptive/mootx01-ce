// KeyedOpenCipherCheckFixtures.swift
// KeyedOpenCipherCheckTests setup: the key, schema and shard SQL, the keyed configuration, the cipher-status seam and the readers.

import Foundation
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import EstateEncryption

extension KeyedOpenCipherCheckTests {

    /// A 32-byte full-database key. Its hex form must never appear in a refusal.
    static let key = Data((0..<32).map { UInt8(truncatingIfNeeded: $0 &* 13 &+ 7) })

    static var keyHex: String {
        key.map { String(format: "%02x", $0) }.joined()
    }

    static let schema = SchemaDeclaration(
        kitID: "KeyedOpenCipherCheck",
        version: 1,
        tables: [TableDeclaration(
            name: "items",
            columns: [.text("id"), .text("val", nullable: true)],
            primaryKey: ["id"])])

    static let copyItems =
        "INSERT OR REPLACE INTO items (id, val) SELECT id, val FROM shard.items ORDER BY id"

    static let shardDDL = "CREATE TABLE \"items\" (\"id\" TEXT PRIMARY KEY NOT NULL, \"val\" TEXT)"

    static let plaintextHeader = Data("SQLite format 3\0".utf8)

    /// A keyed (Mode 3) configuration for a file at `url`.
    func keyedConfiguration(_ url: URL) -> EstateConfiguration {
        EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5),
            encryptionConfig: .fullDatabase(key: Self.key))
    }

    /// Runs `body` with the cipher-status seam set to `status`. The seam is a
    /// task-local, so it holds only inside `body` and is restored on every exit.
    func withCipherStatus<T>(_ status: String, _ body: () async throws -> T) async throws -> T {
        try await EstateEncryptionMigrator.$cipherStatusOverride.withValue(
            EstateEncryptionMigrator.CipherStatusOverride(status: status)) {
            try await body()
        }
    }

    /// The text of the `StorageError.backendError` that `body` throws. Returns nil,
    /// and records an issue naming `what`, when `body` returns or throws another type.
    func backendErrorText(_ what: String, _ body: () async throws -> Void) async -> String? {
        do {
            try await body()
            Issue.record("\(what): expected StorageError.backendError, but the call returned")
        } catch StorageError.backendError(let underlying) {
            return underlying
        } catch {
            Issue.record("\(what): expected StorageError.backendError, got \(error)")
        }
        return nil
    }

    /// The size of the file at `url`, or nil when nothing is there.
    func fileBytes(_ url: URL) -> Int? {
        guard FileManager.default.fileExists(atPath: url.path) else { return nil }
        let attributes = try? FileManager.default.attributesOfItem(atPath: url.path)
        return (attributes?[.size] as? NSNumber)?.intValue
    }

    /// The `val` of row `id` in `items`, or nil when the row is absent.
    static func value(_ estate: SQLiteStorage, _ id: String) async throws -> String? {
        let rows = try await estate.rowStore.query(table: "items",
            where: .eq(Column(table: "items", name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil)
        guard case .text(let s)? = rows.first?["val"] else { return nil }
        return s
    }

    /// The number of rows in `items`.
    static func rowCount(_ estate: SQLiteStorage) async throws -> Int {
        try await estate.rowStore.count(table: "items", where: nil)
    }
}
