// InMemoryComparatorTests.swift
//
// Equality predicates (.eq, .neq, .in) on .blob / .json / .fingerprint / .array
// values in the InMemory backend.
//
// Tests exercise the public RowStore predicate API (insert + query/count with
// .eq, .neq, .in) so behaviour is verified end-to-end through the evaluator,
// not through the internal comparator directly.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, Bradley-Terry and the like) are
// published by SubstrateTypes / SubstrateKernel / SubstrateML; do not
// reimplement them in this file.
// ─────────────────────────────────────────────────────────────────

struct InMemoryComparatorTests {

    // MARK: - Schema helpers

    /// A flexible single-table schema whose columns cover every TypedValue case
    /// the comparator orders: blob, json, fingerprint, and a blob column holding
    /// array values (ColumnType has no .array variant; InMemory stores any
    /// TypedValue regardless of declared column type).
    func makeSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "ComparatorTestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [
                        .uuid("id"),
                        .blob("blob_col"),
                        .json("json_col"),
                        .fingerprint("fp_col"),
                        // No .array ColumnType; InMemory doesn't validate
                        // TypedValue against the declared column type, so
                        // we declare this as blob and store arrays.
                        .blob("arr_col", nullable: true)
                    ],
                    primaryKey: ["id"]
                )
            ]
        )
    }

    func makeStorage() async throws -> InMemoryStorage {
        let s = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await s.open(schema: makeSchema())
        return s
    }

    func col(_ name: String) -> Column {
        Column(table: "items", name: name)
    }

    // MARK: - blob

    @Test func blobEqMatchesIdenticalBytes() async throws {
        let s = try await makeStorage()
        let payload = Data([0xDE, 0xAD, 0xBE, 0xEF])
        let other   = Data([0x00, 0x01, 0x02, 0x03])
        let id1 = UUID(); let id2 = UUID()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(id1), "blob_col": .blob(payload)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(id2), "blob_col": .blob(other)])

        // .eq must match only the identical bytes
        let eq = try await s.rowStore.query(
            table: "items", where: .eq(col("blob_col"), .blob(payload)))
        #expect(eq.count == 1, "blob .eq must match the row with identical bytes")
        #expect(eq[0]["id"] == .uuid(id1))
    }

    @Test func blobNeqFalseForEqualBytes() async throws {
        let s = try await makeStorage()
        let payload = Data([0x01, 0x02, 0x03])
        let id = UUID()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(id), "blob_col": .blob(payload)])

        // .neq with the SAME value must return 0 matching rows
        let neq = try await s.rowStore.count(
            table: "items", where: .neq(col("blob_col"), .blob(payload)))
        #expect(neq == 0, "blob .neq against identical bytes must not match")
    }

    @Test func blobNeqTrueForDifferentBytes() async throws {
        let s = try await makeStorage()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "blob_col": .blob(Data([0xAA]))])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "blob_col": .blob(Data([0xBB]))])

        let neq = try await s.rowStore.count(
            table: "items", where: .neq(col("blob_col"), .blob(Data([0xAA]))))
        #expect(neq == 1, "blob .neq must match rows with different bytes")
    }

    @Test func blobInMatchesMembership() async throws {
        let s = try await makeStorage()
        let a = Data([0x01]); let b = Data([0x02]); let c = Data([0x03])
        let idA = UUID(); let idB = UUID(); let idC = UUID()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idA), "blob_col": .blob(a)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idB), "blob_col": .blob(b)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idC), "blob_col": .blob(c)])

        let inResult = try await s.rowStore.query(
            table: "items",
            where: .in(col("blob_col"), [.blob(a), .blob(c)]))
        #expect(inResult.count == 2, "blob .in must match rows whose value is in the set")
        let returnedIDs = Set(inResult.compactMap { $0["id"] })
        #expect(returnedIDs.contains(.uuid(idA)))
        #expect(returnedIDs.contains(.uuid(idC)))
        #expect(!returnedIDs.contains(.uuid(idB)))
    }

    // MARK: - json

    @Test func jsonEqMatchesIdenticalBytes() async throws {
        let s = try await makeStorage()
        let payload = Data(#"{"key":"value"}"#.utf8)
        let other   = Data(#"{"key":"other"}"#.utf8)
        let id1 = UUID(); let id2 = UUID()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(id1), "json_col": .json(payload)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(id2), "json_col": .json(other)])

        let eq = try await s.rowStore.query(
            table: "items", where: .eq(col("json_col"), .json(payload)))
        #expect(eq.count == 1, "json .eq must match the row with identical bytes")
        #expect(eq[0]["id"] == .uuid(id1))
    }

    @Test func jsonNeqFalseForEqualBytes() async throws {
        let s = try await makeStorage()
        let payload = Data(#"{"x":1}"#.utf8)
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "json_col": .json(payload)])

        let neq = try await s.rowStore.count(
            table: "items", where: .neq(col("json_col"), .json(payload)))
        #expect(neq == 0, "json .neq against identical bytes must not match")
    }

    @Test func jsonNeqTrueForDifferentBytes() async throws {
        let s = try await makeStorage()
        let p1 = Data(#"{"v":1}"#.utf8)
        let p2 = Data(#"{"v":2}"#.utf8)
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "json_col": .json(p1)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "json_col": .json(p2)])

        let neq = try await s.rowStore.count(
            table: "items", where: .neq(col("json_col"), .json(p1)))
        #expect(neq == 1, "json .neq must match rows with different bytes")
    }

    @Test func jsonInMatchesMembership() async throws {
        let s = try await makeStorage()
        let a = Data(#"{"n":1}"#.utf8)
        let b = Data(#"{"n":2}"#.utf8)
        let c = Data(#"{"n":3}"#.utf8)
        let idA = UUID(); let idB = UUID(); let idC = UUID()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idA), "json_col": .json(a)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idB), "json_col": .json(b)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idC), "json_col": .json(c)])

        let inResult = try await s.rowStore.query(
            table: "items",
            where: .in(col("json_col"), [.json(a), .json(b)]))
        #expect(inResult.count == 2, "json .in must match rows whose value is in the set")
        let ids = Set(inResult.compactMap { $0["id"] })
        #expect(ids.contains(.uuid(idA)))
        #expect(ids.contains(.uuid(idB)))
        #expect(!ids.contains(.uuid(idC)))
    }
}
