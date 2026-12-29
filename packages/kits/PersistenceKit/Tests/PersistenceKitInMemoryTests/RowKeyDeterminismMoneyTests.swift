// RowKeyDeterminismMoneyTests.swift
//
// Row-key determinism for the InMemory backend: InMemoryStorage.resolveOrAllocateKey.
//
// Two independent storage instances (the model of two federation spokes, each with
// its own local database) writing a row with the same single-column `.text`
// primary-key value must resolve to the same internal `RowKey`. A random RowKey per
// instance would break ConvergenceKit's HLC-ordering gates, which key their
// bookkeeping by RowKey. The ConvergenceKit tests cover the downstream ordering
// symptom; this file checks the mechanism at the PersistenceKit layer, with no
// ConvergenceKit dependency.
//
// Covers both a UUID-shaped `.text` id and a non-UUID `.text` id; both must resolve
// identically across independent instances. A composite primary key derives
// the `RowKeyDerivation.compositeRowKey` shared vectors, and a single `.int`
// primary key the `RowKeyDerivation.integerRowKey` ones.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory

@Suite("InMemoryStorage resolves the SAME RowKey across independent instances")
struct RowKeyDeterminismMoneyTests {

    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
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
        return storage
    }

    @Test("two independent storage instances resolve the SAME RowKey for the same UUID-shaped .text PK value")
    func sameUUIDShapedTextPKResolvesSameKeyAcrossInstances() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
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
                "two independent storage instances must resolve the SAME RowKey for the same .text PK value")
    }

    /// Genuinely non-UUID `.text` id: two instances must still resolve it to the
    /// same RowKey, without relying on UUID parsing.
    @Test("two independent storage instances resolve the SAME RowKey for the same non-UUID .text PK value")
    func sameNonUUIDTextPKResolvesSameKeyAcrossInstances() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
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
                "two independent storage instances must resolve the SAME RowKey for the same non-UUID .text PK value")
        // Cross-check against the shared vector (RowKeyDerivationConformanceTests.swift).
        #expect(handleA.key.uuidString == "5653F1D5-D5DE-5B4F-A820-E6BA150A14E2")
    }

    @Test("a .uuid-typed PK is unaffected — the fast path is unchanged")
    func uuidTypedPKUnaffected() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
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

    @Test("a composite PK derives the compositeRowKey shared vectors, the same on every instance")
    func compositePKDerivesSharedVectorAcrossInstances() async throws {
        func makeCompositeStorage() async throws -> any Storage {
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await storage.open(schema: SchemaDeclaration(
                kitID: "TestKit", version: 1,
                tables: [TableDeclaration(name: "composite", columns: [.text("a"), .text("b")], primaryKey: ["a", "b"])],
                indices: [], migrations: []
            ))
            return storage
        }
        let rows: [([String: TypedValue], String)] = [
            (["a": .text("a:b"), "b": .text("c")], "f034aecf-4a88-53b0-ab87-312a99011d76"),
            (["a": .text("a"), "b": .text("b:c")], "7d3c3c19-8765-56ba-a329-ae829c64183d"),
        ]
        let storage = try await makeCompositeStorage()
        for (values, expected) in rows {
            let handle = try await storage.rowStore.insert(table: "composite", values: values)
            #expect(handle.key == UUID(uuidString: expected), "\(values) derives its shared vector")
        }
        let fresh = try await makeCompositeStorage()
        let handle = try await fresh.rowStore.insert(table: "composite", values: rows[0].0)
        #expect(handle.key == UUID(uuidString: rows[0].1), "a second store derives the same key")
    }

    /// Rust twin: `integer_pk_resolves_shared_vector_key_across_instances`.
    @Test("a single int PK announces the integerRowKey shared vector on insert, update and delete", arguments: [
        (Int64(1), "24645161-17d4-5be8-bc7b-3721c9a75bc5"),
        (Int64(-1), "2506ca0c-6230-5fc6-bab0-735ca1f709a4"),
        (Int64.max, "689af5fc-c45f-595b-965c-ae839ec6010d"),
    ])
    func integerPKDerivesSharedVectorAcrossInstances(_ vector: (Int64, String)) async throws {
        let (id, expectedText) = vector
        let expected = try #require(UUID(uuidString: expectedText))
        func makeIntegerStorage() async throws -> any Storage {
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await storage.open(schema: SchemaDeclaration(
                kitID: "TestKit", version: 1,
                tables: [TableDeclaration(name: "items", columns: [.int("id"), .text("note")], primaryKey: ["id"])],
                indices: [], migrations: []
            ))
            return storage
        }
        let storage = try await makeIntegerStorage()
        let stream = storage.observer.observe(table: "items", events: [.insert, .update, .delete])
        let handle = try await storage.rowStore.insert(table: "items", values: ["id": .int(id), "note": .text("before")])
        let predicate = StoragePredicate.eq(Column(table: "items", name: "id"), .int(id))
        _ = try await storage.rowStore.update(table: "items", values: ["note": .text("after")], where: predicate)
        _ = try await storage.rowStore.delete(table: "items", where: predicate)
        // The marker ends the read even when update or delete announces nothing.
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .int(id), "note": .text("marker")])
        var changes: [TableChange] = []
        for await change in stream {
            if change.event == .insert, change.values?["note"] == .text("marker") { break }
            changes.append(change)
        }
        let other = try await makeIntegerStorage().rowStore.insert(
            table: "items", values: ["id": .int(id), "note": .text("before")])

        #expect(handle.key == expected, "\(id): insert handle")
        #expect(changes.map(\.event) == [.insert, .update, .delete], "\(id): one change per operation")
        #expect(changes.map(\.rowKey) == [expected, expected, expected], "\(id): every change carries the vector")
        #expect(other.key == expected, "\(id): a second store derives the same key")
    }
}
