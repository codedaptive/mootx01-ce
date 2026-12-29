// RowKeyDeterminismMoneyTests.swift
//
// Row-key determinism for the SQLite backend: SQLiteBackend.extractRowKey.
//
// The same property as PersistenceKitInMemoryTests/RowKeyDeterminismMoneyTests.swift,
// checked on the production SQLite backend: two INDEPENDENT SQLite
// databases (two separate temp files — the direct model of two federation
// spokes, each with their own local .sqlite file) writing a row with the
// SAME single-column `.text` primary-key VALUE must resolve to the SAME
// internal `RowKey`.
//
// `extractRowKey` (`SQLiteBackend.extractRowKey`, SQLiteBackend+RowKeys.swift) parses a UUID-shaped `.text` PK
// value deterministically (`UUID(uuidString:)`), so that case is covered here too.
// A genuinely non-UUID value must resolve identically across independent SQLite
// databases; that case needs a SHA-256 derivation.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLiteStorage resolves the SAME RowKey across independent databases", .persistenceScratchDirectory)
struct RowKeyDeterminismMoneyTests {

    func makeStorage() throws -> SQLiteStorage {
        let dbURL = PersistenceScratchDirectory.url("test.sqlite")
        return try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
    }

    func openWidgetsSchema(_ storage: SQLiteStorage) async throws {
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "widgets",
                    columns: [.text("id"), .text("note")],
                    primaryKey: ["id"]
                )
            ],
            indices: [],
            migrations: []
        ))
    }

    @Test("two independent SQLite databases resolve the SAME RowKey for the same UUID-shaped .text PK value")
    func sameUUIDShapedTextPKResolvesSameKeyAcrossDatabases() async throws {
        let storageA = try makeStorage()
        let storageB = try makeStorage()
        try await openWidgetsSchema(storageA)
        try await openWidgetsSchema(storageB)
        let idValue = UUID().uuidString

        let handleA = try await storageA.rowStore.upsert(
            table: "widgets", values: ["id": .text(idValue), "note": .text("from A")],
            conflictColumns: ["id"]
        )
        let handleB = try await storageB.rowStore.upsert(
            table: "widgets", values: ["id": .text(idValue), "note": .text("from B")],
            conflictColumns: ["id"]
        )

        #expect(handleA.key == handleB.key,
                "two independent SQLite databases must resolve the SAME RowKey for the same UUID-shaped .text PK value")
    }

    /// Genuinely non-UUID id: `UUID(uuidString:)` cannot parse it, so it needs the
    /// SHA-256 derivation to resolve identically across databases.
    @Test("two independent SQLite databases resolve the SAME RowKey for the same non-UUID .text PK value")
    func sameNonUUIDTextPKResolvesSameKeyAcrossDatabases() async throws {
        let storageA = try makeStorage()
        let storageB = try makeStorage()
        try await openWidgetsSchema(storageA)
        try await openWidgetsSchema(storageB)
        let idValue = "widget-alpha"

        let handleA = try await storageA.rowStore.upsert(
            table: "widgets", values: ["id": .text(idValue), "note": .text("from A")],
            conflictColumns: ["id"]
        )
        let handleB = try await storageB.rowStore.upsert(
            table: "widgets", values: ["id": .text(idValue), "note": .text("from B")],
            conflictColumns: ["id"]
        )

        #expect(handleA.key == handleB.key,
                "two independent SQLite databases must resolve the SAME RowKey for the same non-UUID .text PK value")
        // Cross-check against the shared vector (RowKeyDerivationConformanceTests.swift,
        // row_key_derivation/tests.rs, MerkleRollupTests+DeterministicUUID.swift's gap-5 cross-check).
        #expect(handleA.key.uuidString == "5653F1D5-D5DE-5B4F-A820-E6BA150A14E2")
    }

    @Test("a .uuid-typed PK is unaffected — the fast path is unchanged")
    func uuidTypedPKUnaffected() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit", version: 1,
            tables: [TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])],
            indices: [], migrations: []
        ))
        let id = UUID()
        let handle = try await storage.rowStore.upsert(
            table: "items", values: ["id": .uuid(id), "note": .text("x")], conflictColumns: ["id"]
        )
        #expect(handle.key == id, "a .uuid PK's value IS the RowKey")
    }
}
