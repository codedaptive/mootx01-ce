// InMemoryComparatorTests+Fingerprint.swift
//
// InMemoryComparatorTests: equality predicates on .fingerprint values. The suite
// and its schema helpers are in InMemoryComparatorTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension InMemoryComparatorTests {

    // MARK: - fingerprint

    @Test func fingerprintEqMatchesIdenticalValue() async throws {
        let s = try await makeStorage()
        let fp1 = Fingerprint256(block0: 0xAAAA, block1: 0xBBBB, block2: 0xCCCC, block3: 0xDDDD)
        let fp2 = Fingerprint256(block0: 0x1111, block1: 0x2222, block2: 0x3333, block3: 0x4444)
        let id1 = UUID(); let id2 = UUID()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(id1), "fp_col": .fingerprint(fp1)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(id2), "fp_col": .fingerprint(fp2)])

        let eq = try await s.rowStore.query(
            table: "items", where: .eq(col("fp_col"), .fingerprint(fp1)))
        #expect(eq.count == 1, "fingerprint .eq must match the row with identical blocks")
        #expect(eq[0]["id"] == .uuid(id1))
    }

    @Test func fingerprintNeqFalseForEqualValue() async throws {
        let s = try await makeStorage()
        let fp = Fingerprint256(block0: 10, block1: 20, block2: 30, block3: 40)
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "fp_col": .fingerprint(fp)])

        let neq = try await s.rowStore.count(
            table: "items", where: .neq(col("fp_col"), .fingerprint(fp)))
        #expect(neq == 0, "fingerprint .neq against identical value must not match")
    }

    @Test func fingerprintNeqTrueForDifferentValue() async throws {
        let s = try await makeStorage()
        let fpA = Fingerprint256(block0: 1, block1: 0, block2: 0, block3: 0)
        let fpB = Fingerprint256(block0: 2, block1: 0, block2: 0, block3: 0)
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "fp_col": .fingerprint(fpA)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(UUID()), "fp_col": .fingerprint(fpB)])

        let neq = try await s.rowStore.count(
            table: "items", where: .neq(col("fp_col"), .fingerprint(fpA)))
        #expect(neq == 1, "fingerprint .neq must match rows with different block values")
    }

    @Test func fingerprintInMatchesMembership() async throws {
        let s = try await makeStorage()
        let fpA = Fingerprint256(block0: 100, block1: 0, block2: 0, block3: 0)
        let fpB = Fingerprint256(block0: 200, block1: 0, block2: 0, block3: 0)
        let fpC = Fingerprint256(block0: 300, block1: 0, block2: 0, block3: 0)
        let idA = UUID(); let idB = UUID(); let idC = UUID()
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idA), "fp_col": .fingerprint(fpA)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idB), "fp_col": .fingerprint(fpB)])
        _ = try await s.rowStore.insert(table: "items",
            values: ["id": .uuid(idC), "fp_col": .fingerprint(fpC)])

        let inResult = try await s.rowStore.query(
            table: "items",
            where: .in(col("fp_col"), [.fingerprint(fpA), .fingerprint(fpC)]))
        #expect(inResult.count == 2, "fingerprint .in must match rows whose value is in the set")
        let ids = Set(inResult.compactMap { $0["id"] })
        #expect(ids.contains(.uuid(idA)))
        #expect(ids.contains(.uuid(idC)))
        #expect(!ids.contains(.uuid(idB)))
    }
}
