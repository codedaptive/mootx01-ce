// ConformanceRunner+AppendOnly.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Append-only fixtures

    func appendOnlyFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.appendOnlySchema)
        defer { Task { await storage.close() } }

        let id1 = UUID(), id2 = UUID()
        _ = try await storage.rowStore.insert(
            table: "ledger",
            values: ["id": .uuid(id1), "entry": .text("first"), "amount": .int(100)]
        )
        _ = try await storage.rowStore.insert(
            table: "ledger",
            values: ["id": .uuid(id2), "entry": .text("second"), "amount": .int(200)]
        )

        // UPDATE must be rejected.
        var updateThrew = false
        do {
            _ = try await storage.rowStore.update(
                table: "ledger",
                values: ["amount": .int(999)],
                where: .eq(Column(table: "ledger", name: "id"), .uuid(id1))
            )
        } catch {
            updateThrew = true
        }
        #expect(updateThrew, "\(backendName): UPDATE rejected on append-only table")

        // DELETE must be rejected.
        var deleteThrew = false
        do {
            _ = try await storage.rowStore.delete(
                table: "ledger",
                where: .eq(Column(table: "ledger", name: "id"), .uuid(id1))
            )
        } catch {
            deleteThrew = true
        }
        #expect(deleteThrew, "\(backendName): DELETE rejected on append-only table")

        // Both rows survive: no mutation took effect.
        let total = try await storage.rowStore.count(table: "ledger", where: nil)
        #expect(total == 2, "\(backendName): append-only rows intact after rejected mutations")
        let firstRow = try await storage.rowStore.query(
            table: "ledger",
            where: .eq(Column(table: "ledger", name: "id"), .uuid(id1))
        )
        #expect(firstRow[0]["amount"] == .int(100),
                "\(backendName): original value unchanged after rejected UPDATE")
    }
}
