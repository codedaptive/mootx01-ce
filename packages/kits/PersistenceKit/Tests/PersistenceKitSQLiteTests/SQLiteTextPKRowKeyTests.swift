// SQLiteTextPKRowKeyTests.swift
//
// A single-column TEXT primary key on SQLite (PERSISTENCEKIT_SPEC D-1, D-2;
// LOCUSKIT_SPEC B-7c): the row is stored whole, a NUL and its tail included,
// and the key the delete path announces (`fetchMatchingRowKeys`) is the one
// the insert announced, `RowKeyDerivation.deterministicRowKey(from:)` of the
// whole text, for UUID text and every other form.
// `sqlite::text_pk_row_key_tests::matching_keys_are_the_insert_keys_and_text_is_stored_whole`.
//
// The delete path's key read is called directly on the backend actor rather
// than through an observer subscription, which registers asynchronously and
// would need a timed wait.

import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLite TEXT primary key: stored whole, announced under the insert key", .persistenceScratchDirectory)
struct SQLiteTextPKRowKeyTests {

    private func makeStorage() async throws -> SQLiteStorage {
        let dbURL = PersistenceScratchDirectory.url("text-pk-row-key.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "text-pk-row-key-test",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "kg_facts",
                    columns: [ColumnDeclaration.text("id"), ColumnDeclaration.text("note")],
                    primaryKey: ["id"]
                ),
            ]
        ))
        return storage
    }

    @Test("the delete path announces the insert key, and the text is stored whole")
    func matchingKeysAreTheInsertKeysAndTextIsStoredWhole() async throws {
        let storage = try await makeStorage()
        for id in [
            "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D",
            "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\u{0}x",
            "a1b2c3d4e5f64a7b8c9d0e1f2a3b4c5d",
            "{a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d}",
            "fact-not-a-uuid",
        ] {
            let handle = try await storage.rowStore.insert(
                table: "kg_facts",
                values: ["id": .text(id), "note": .text("gate")]
            )
            #expect(handle.key == RowKeyDerivation.deterministicRowKey(from: id), "\(id.debugDescription): insert key")
            let predicate = StoragePredicate.eq(Column(table: "kg_facts", name: "id"), .text(id))
            let rows = try await storage.rowStore.query(
                table: "kg_facts", where: predicate, orderBy: [], limit: nil, offset: nil
            )
            #expect(rows.count == 1, "\(id.debugDescription): found by its whole text")
            #expect(rows.first?["id"] == .text(id), "\(id.debugDescription): stored whole")
            let keys = try await storage.backend.fetchMatchingRowKeys(table: "kg_facts", predicate: predicate)
            #expect(keys == [handle.key], "\(id.debugDescription): the announced key is the insert's")
        }
    }
}
