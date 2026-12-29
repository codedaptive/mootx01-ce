// OpenExistingCacheTests.swift
//
// `openExisting(schema:)` on SQLite evicts the storage's present-read cache on
// success and on failure, as `open(schema:)` does. A row read before the
// registration is decoded with no declaration, by storage class, and the
// hot tier keeps that decoding. After `openExisting` reads decode by the
// declared types, so an entry that survived would answer with the old decoding.
//
// The legacy layout: a raw `legacy(id TEXT, made TEXT)` table holds one row whose
// `made` is ISO-8601 timestamp text. Before registration `made` reads as text;
// declared as a timestamp it reads as a `Date`, so the two decodings differ.
//
// The estate is written and closed with caching disabled before the caching
// handle is opened, so no write invalidation is pending when the row is warmed.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

private let legacyID = UUID()
private let madeText = "2026-03-04T05:06:07.000Z"

private let createLegacy = "CREATE TABLE legacy (id TEXT PRIMARY KEY, made TEXT)"
private let seedLegacy = "INSERT INTO legacy (id, made) VALUES ('\(legacyID.uuidString)', '\(madeText)')"

/// `legacy(id uuid, made timestamp)` as the registering store declares it.
private func legacySchema(version: Int) -> SchemaDeclaration {
    SchemaDeclaration(
        kitID: "legacy", version: version,
        tables: [TableDeclaration(
            name: "legacy", columns: [.uuid("id"), .timestamp("made")], primaryKey: ["id"])])
}

private let cacheConfig = EstateCacheConfig(enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2)

@Suite("SQLite openExisting and the caching hot tier", .persistenceScratchDirectory)
struct OpenExistingCacheSQLiteTests {

    /// Writes the legacy estate at `url` through an uncached store, then closes it.
    private func writeLegacyEstate(_ url: URL) async throws {
        let setup = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0), cacheConfig: .disabled))
        try await setup.seedLegacy(version: 3, create: createLegacy, seed: seedLegacy)
        await setup.close()
    }

    /// A caching store on the legacy estate with the `legacy` table not yet
    /// registered, and the `legacy` row read once so the hot tier holds it.
    private func warmStorage(_ url: URL) async throws -> (SQLiteStorage, CachingRowStore) {
        try await writeLegacyEstate(url)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0), cacheConfig: cacheConfig))
        let cache = try #require(storage.rowStore as? CachingRowStore)
        let before = try await readLegacy(storage)
        #expect(before["made"] == .text(madeText), "an unregistered table reads by storage class, so made is text")
        try #require(await cache.isCached(table: "legacy", key: legacyID),
                     "the read must leave the row in the hot tier before openExisting")
        return (storage, cache)
    }

    /// The `legacy` row, read by key through the storage's row store.
    private func readLegacy(_ storage: SQLiteStorage) async throws -> StorageRow {
        let rows = try await storage.rowStore.query(
            table: "legacy", where: .eq(Column(table: "legacy", name: "id"), .uuid(legacyID)),
            orderBy: [], limit: 1, offset: nil)
        return try #require(rows.first)
    }

    /// The warm entry holds `made` as text. After a successful openExisting the
    /// next read decodes `made` by its declared type, and the entry is gone.
    @Test func openExistingEvictsWarmRowOnSuccess() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let (storage, cache) = try await warmStorage(url)

        try await storage.openExisting(schema: legacySchema(version: 3))

        #expect(await cache.isCached(table: "legacy", key: legacyID) == false,
                "a successful openExisting must evict the present-read cache")
        let after = try await readLegacy(storage)
        let expected = try #require(ISO8601.date(from: madeText))
        #expect(after["made"] == .timestamp(expected),
                "after registration made reads as its declared timestamp (the read returned \(String(describing: after["made"])))")
        #expect(after["id"] == .uuid(legacyID))
        await storage.close()
    }

    /// A refused openExisting (the stored ledger version differs from the declared
    /// one) evicts the cache as well, as a failed `open(schema:)` does.
    @Test func openExistingEvictsWarmRowOnFailure() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let (storage, cache) = try await warmStorage(url)

        await #expect(throws: StorageError.self,
                      "a declaration at version 4 against a ledger at version 3 must be refused") {
            try await storage.openExisting(schema: legacySchema(version: 4))
        }

        #expect(await cache.isCached(table: "legacy", key: legacyID) == false,
                "a refused openExisting must evict the present-read cache")
        await storage.close()
    }
}
