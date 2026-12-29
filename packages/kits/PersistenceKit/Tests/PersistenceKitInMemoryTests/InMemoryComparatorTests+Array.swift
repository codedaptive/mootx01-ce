// InMemoryComparatorTests+Array.swift
//
// InMemoryComparatorTests: equality predicates on .array values. The suite and
// its schema helpers are in InMemoryComparatorTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension InMemoryComparatorTests {

    // MARK: - array

    @Test func arrayEqMatchesIdenticalElements() async throws {
        let s = try await makeStorage()
        // InMemory does not validate TypedValue against declared ColumnType;
        // storing .array in a .blob column works correctly.
        let arrA: TypedValue = .array([.int(1), .text("hello")])
        let arrB: TypedValue = .array([.int(2), .text("world")])
        let id1 = UUID(); let id2 = UUID()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(id1), "arr_col": arrA])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(id2), "arr_col": arrB])

        let eq = try await s.rowStore.query(
            table: "items", where: .eq(col("arr_col"), arrA))
        #expect(eq.count == 1, "array .eq must match the row with identical elements")
        #expect(eq[0]["id"] == .uuid(id1))
    }

    @Test func arrayNeqFalseForEqualElements() async throws {
        let s = try await makeStorage()
        let arr: TypedValue = .array([.int(42), .bool(true)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "arr_col": arr])

        let neq = try await s.rowStore.count(
            table: "items", where: .neq(col("arr_col"), arr))
        #expect(neq == 0, "array .neq against identical value must not match")
    }

    @Test func arrayNeqTrueForDifferentElements() async throws {
        let s = try await makeStorage()
        let arr1: TypedValue = .array([.int(1)])
        let arr2: TypedValue = .array([.int(2)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "arr_col": arr1])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "arr_col": arr2])

        let neq = try await s.rowStore.count(
            table: "items", where: .neq(col("arr_col"), arr1))
        #expect(neq == 1, "array .neq must match rows with different elements")
    }

    @Test func arrayInMatchesMembership() async throws {
        let s = try await makeStorage()
        let arrA: TypedValue = .array([.int(10)])
        let arrB: TypedValue = .array([.int(20)])
        let arrC: TypedValue = .array([.int(30)])
        let idA = UUID(); let idB = UUID(); let idC = UUID()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idA), "arr_col": arrA])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idB), "arr_col": arrB])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idC), "arr_col": arrC])

        let inResult = try await s.rowStore.query(
            table: "items",
            where: .in(col("arr_col"), [arrA, arrC]))
        #expect(inResult.count == 2, "array .in must match rows whose value is in the set")
        let ids = Set(inResult.compactMap { $0["id"] })
        #expect(ids.contains(.uuid(idA)))
        #expect(ids.contains(.uuid(idC)))
        #expect(!ids.contains(.uuid(idB)))
    }

    /// Arrays of different lengths that share a common prefix must compare
    /// correctly (shorter < longer when prefix elements are equal).
    @Test func arrayNeqDifferentLengths() async throws {
        let s = try await makeStorage()
        let short: TypedValue = .array([.int(1)])
        let long:  TypedValue = .array([.int(1), .int(2)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "arr_col": short])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "arr_col": long])

        // Neither matches the other via .eq
        let eqShort = try await s.rowStore.count(
            table: "items", where: .eq(col("arr_col"), short))
        let eqLong = try await s.rowStore.count(
            table: "items", where: .eq(col("arr_col"), long))
        #expect(eqShort == 1, "shorter array must only match itself")
        #expect(eqLong  == 1, "longer array must only match itself")
    }
}
