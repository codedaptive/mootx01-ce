// SensitivityFilteredBlockTests.swift
//
// `SensitivityFilteredStorage` hands a transaction block its filter over the
// transaction's own row store (PERSISTENCEKIT_SPEC B-2a). An inbound sync write
// made inside a block passes the same ceiling gate as one made through
// `rowStore`, and a block that fails rolls back every write it made through the
// filtered handle.

import Testing
import Foundation
import PersistenceKit
@testable import LocusKit

private struct RolledBack: Error {}

@Suite("SensitivityFilteredBlockTests", .scratchDirectory)
struct SensitivityFilteredBlockTests {

    private static let schema = SchemaDeclaration(
        kitID: "SensitivityFilteredBlock",
        version: 1,
        tables: [TableDeclaration(name: "items",
            columns: [.text("id"), .bitmap("adjectiveBitmap")],
            primaryKey: ["id"])])

    /// adjectiveBitmap with the sensitivity tier field (bits 6–11) set to `tier`.
    private func row(_ id: String, tier: AdjectiveSensitivity) -> [String: TypedValue] {
        ["id": .text(id), "adjectiveBitmap": .bitmap(Int64(tier.rawValue) << 6)]
    }

    private func ids(_ storage: any Storage) async throws -> Set<String> {
        let rows = try await storage.rowStore.query(table: "items", where: nil, orderBy: [], limit: nil, offset: nil)
        return Set(rows.compactMap { if case .text(let id) = $0["id"] { return id } else { return nil } })
    }

    @Test("an above-ceiling inbound write inside a block is refused by the ceiling gate")
    func blockInboundWriteIsGated() async throws {
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        try await base.open(schema: Self.schema)
        let filtered = SensitivityFilteredStorage(wrapping: base, ceiling: .elevated, now: TestInstant.clock)
        await #expect(throws: SensitivityCeilingError.self) {
            try await filtered.transaction { txn in
                _ = try await txn.rowStore.insertSync(table: "items", values: row("secret", tier: .secret))
            }
        }
        #expect(try await ids(base).isEmpty)
    }

    @Test("a failed block rolls back the admitted writes it made through the filtered handle")
    func failedBlockRollsBackFilteredWrites() async throws {
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        try await base.open(schema: Self.schema)
        let filtered = SensitivityFilteredStorage(wrapping: base, ceiling: .elevated, now: TestInstant.clock)
        await #expect(throws: RolledBack.self) {
            try await filtered.transaction { txn in
                _ = try await txn.rowStore.insertSync(table: "items", values: row("synced", tier: .normal))
                _ = try await txn.rowStore.insert(table: "items", values: row("local", tier: .secret))
                throw RolledBack()
            }
        }
        #expect(try await ids(base).isEmpty)
        try await filtered.transaction { txn in
            _ = try await txn.rowStore.insertSync(table: "items", values: row("synced", tier: .normal))
        }
        #expect(try await ids(base) == ["synced"])
    }
}
