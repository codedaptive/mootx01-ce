// RowKeyDerivationAgreementTests.swift
//
// Gate: public RowKeyDerivation.deterministicRowKey returns THE SAME value
// the SQLite backend assigns as the RowKey of a single-column TEXT-PK row.
//
// This is the cross-seam conformance gate for RowKeyDerivation, which is public API.
//
// What it proves: the public contract point 1 — "the returned value IS the
// RowKey the storage layer assigns to a single-column TEXT-primary-key row
// carrying that id, in every backend." Exercised here against the SQLite
// backend because that is the production path for kg_facts rows.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite

@Suite("RowKeyDerivation public contract — SQLite backend agreement (KGFACT_AUDIT U1)", .scratchDirectory)
struct RowKeyDerivationAgreementTests {

    // MARK: - Helpers

    /// Fresh SQLite storage with a minimal kg_facts-shaped table (TEXT primary
    /// key named "id"). Each test gets its own temporary database file, so the
    /// two cases cannot see each other's rows.
    private func makeStorageAsync() async throws -> SQLiteStorage {
        let url = TestScratch.directory
            .appendingPathComponent("pk-rowkey-agreement-\(UUID().uuidString).sqlite")
        let storage = try TestStorage.sqliteThrowing(url)
        let schema = SchemaDeclaration(
            kitID: "test-rowkey-agreement",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "kg_facts",
                    columns: [
                        ColumnDeclaration.text("id"),
                        ColumnDeclaration.text("note"),
                    ],
                    primaryKey: ["id"]
                )
            ]
        )
        try await storage.open(schema: schema)
        return storage
    }

    // MARK: - Gate tests

    /// Contract point 1 + 3: a non-UUID kg_facts id — the RowKey the SQLite
    /// backend assigns equals deterministicRowKey(from:) of the same id.
    @Test("non-UUID kg_facts id: insert RowKey equals deterministicRowKey(from:)")
    func nonUUIDIdAgreement() async throws {
        let storage = try await makeStorageAsync()
        let id = "fact-not-a-uuid-1"
        let handle = try await storage.rowStore.insert(
            table: "kg_facts",
            values: ["id": .text(id), "note": .text("gate")]
        )
        let derived = RowKeyDerivation.deterministicRowKey(from: id)
        #expect(
            handle.key == derived,
            "kg_facts RowKey for non-UUID id must equal deterministicRowKey(from:)"
        )
    }

    /// Contract point 1 + 2: a UUID-shaped kg_facts id — the RowKey the SQLite
    /// backend assigns equals that UUID (deterministicRowKey passes it through).
    @Test("UUID-shaped kg_facts id: insert RowKey is that UUID unchanged")
    func uuidIdAgreement() async throws {
        let storage = try await makeStorageAsync()
        let id = UUID()
        let handle = try await storage.rowStore.insert(
            table: "kg_facts",
            values: ["id": .text(id.uuidString), "note": .text("gate")]
        )
        let derived = RowKeyDerivation.deterministicRowKey(from: id.uuidString)
        #expect(
            handle.key == derived,
            "kg_facts RowKey for UUID-shaped id must equal deterministicRowKey(from:)"
        )
        #expect(
            handle.key == id,
            "deterministicRowKey passes a UUID-shaped string through unchanged"
        )
    }

    /// Contract point 1 + 2 at the accepted UUID text (LOCUSKIT_SPEC B-7c):
    /// text that is not UUID text, here a hyphenated UUID followed by NUL and
    /// a tail (which Foundation's `UUID(uuidString:)` alone reads as the
    /// UUID) and the simple, braced and urn forms, gets the derived RowKey
    /// from the SQLite backend, the same value deterministicRowKey(from:) gives.
    @Test("non-UUID-text kg_facts ids: insert RowKey equals deterministicRowKey(from:)")
    func nonUUIDTextIdAgreement() async throws {
        let storage = try await makeStorageAsync()
        for id in [
            "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\u{0}x",
            "a1b2c3d4e5f64a7b8c9d0e1f2a3b4c5d",
            "{a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d}",
            "urn:uuid:a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d",
        ] {
            let handle = try await storage.rowStore.insert(
                table: "kg_facts",
                values: ["id": .text(id), "note": .text("gate")]
            )
            #expect(
                handle.key == RowKeyDerivation.deterministicRowKey(from: id),
                "\(id.debugDescription): the SQLite RowKey is the derived row key"
            )
        }
    }

    /// The row SQLite stores carries the whole id, NUL and tail included: it is
    /// found and deleted by that text, its id reads back whole, and its insert
    /// key is `deterministicRowKey(from:)` of the whole text. The delete path's
    /// key is pinned in PersistenceKit's `SQLiteTextPKRowKeyTests`.
    @Test("a NUL-tailed kg_facts id is stored whole and keeps its RowKey")
    func nulTailedIdIsStoredWhole() async throws {
        let storage = try await makeStorageAsync()
        let id = "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\u{0}x"
        let handle = try await storage.rowStore.insert(
            table: "kg_facts",
            values: ["id": .text(id), "note": .text("gate")]
        )
        let rows = try await storage.rowStore.query(
            table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)),
            orderBy: [], limit: nil, offset: nil, columns: ["id"]
        )
        #expect(rows.count == 1, "the row is found by its whole id")
        #expect(rows.first?["id"] == .text(id), "the stored id is the whole text")
        let deleted = try await storage.rowStore.delete(
            table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id))
        )
        #expect(deleted == 1)
        #expect(handle.key == RowKeyDerivation.deterministicRowKey(from: id))
    }
}
