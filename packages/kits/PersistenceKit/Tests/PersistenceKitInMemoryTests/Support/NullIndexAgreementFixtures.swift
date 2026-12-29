// NullIndexAgreementFixtures.swift
//
// The index-and-scan checks of InMemoryNullSemanticsTests (gate 5): a predicate
// on a declared index and on the key index returns what the scan returns.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryNullSemanticsTests {

    /// `predicate` on a declared index over `s` returns `expected`, and the same
    /// rows as on an unindexed store and as the `.or` scan.
    func expectDeclaredIndexMatchesScan(_ predicate: StoragePredicate, expected: Set<String>) async throws {
        let indexed = try await fixtureStore(indices: [IndexDeclaration(name: "ix_t_s", table: nullsTableName, columns: ["s"])])
        let plain = try await fixtureStore()
        let viaIndex = try await queriedIDs(indexed, predicate)
        let viaPlain = try await queriedIDs(plain, predicate)
        let viaScan = try await queriedIDs(indexed, .or([predicate]))
        #expect(viaIndex == expected, "indexed \(predicate): expected \(expected.sorted()), got \(viaIndex.sorted())")
        #expect(viaIndex == viaPlain, "indexed and unindexed stores differ for \(predicate)")
        #expect(viaIndex == viaScan, "index and scan differ for \(predicate)")
    }

    /// Over the fixture table `kv`, `predicate` returns the `v` values `expected`
    /// through the key index, and the same values through the `.or` scan.
    func expectKeyIndexMatchesScan(_ predicate: StoragePredicate, expected: Set<Int64>) async throws {
        let storage = makeStorage()
        let kv = TableDeclaration(name: "kv", columns: [.text("id", nullable: true), .int("v")], primaryKey: ["id"])
        try await storage.open(schema: SchemaDeclaration(kitID: kit, version: 1, tables: [kv]))
        for row: [String: TypedValue] in [
            ["id": .text("k0"), "v": .int(0)], ["id": .text("k1"), "v": .int(1)], ["id": .null, "v": .int(9)],
        ] {
            _ = try await storage.rowStore.insert(table: "kv", values: row)
        }
        let viaIndex = Set(try await storage.rowStore.query(table: "kv", where: predicate).compactMap { $0.values["v"]?.intValueForTest })
        let viaScan = Set(try await storage.rowStore.query(table: "kv", where: .or([predicate])).compactMap { $0.values["v"]?.intValueForTest })
        #expect(viaIndex == expected, "key \(predicate): expected v \(expected.sorted()), got \(viaIndex.sorted())")
        #expect(viaIndex == viaScan, "key index and scan differ for \(predicate)")
    }
}

private extension TypedValue {
    /// The Int64 a test row's `.int` column holds; nil for any other case.
    var intValueForTest: Int64? {
        if case .int(let i) = self { return i }
        return nil
    }
}
