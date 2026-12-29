// ConformanceRunner+Transaction.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Transaction fixtures

    func transactionFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.testSchema)
        defer { Task { await storage.close() } }

        // Commit
        let committedID = UUID()
        try await storage.transaction { txn in
            _ = try await txn.rowStore.insert(
                table: "items",
                values: [
                    "id": .uuid(committedID),
                    "flags": .bitmap(0),
                    "name": .text("committed"),
                    "count": .int(0),
                    "created": .timestamp(Date())
                ]
            )
        }
        let committedCount = try await storage.rowStore.count(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(committedID))
        )
        #expect(committedCount == 1, "\(backendName): committed row persists")

        // Rollback
        struct TestErr: Error {}
        let rolledBackID = UUID()
        var threw = false
        do {
            try await storage.transaction { txn in
                _ = try await txn.rowStore.insert(
                    table: "items",
                    values: [
                        "id": .uuid(rolledBackID),
                        "flags": .bitmap(0),
                        "name": .text("rollback"),
                        "count": .int(0),
                        "created": .timestamp(Date())
                    ]
                )
                throw TestErr()
            }
        } catch is TestErr {
            threw = true
        }
        #expect(threw, "\(backendName): transaction propagated error")
        let rolledBackCount = try await storage.rowStore.count(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rolledBackID))
        )
        #expect(rolledBackCount == 0, "\(backendName): rolled-back row not persisted")
    }
}
