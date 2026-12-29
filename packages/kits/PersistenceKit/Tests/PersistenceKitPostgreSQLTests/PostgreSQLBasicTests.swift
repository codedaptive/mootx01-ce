// PostgreSQLBasicTests.swift
//
// Live on the POSTGRES_TEST_URL env var. Each live case runs on a database of
// its own (`.freshPostgreSQLDatabase`, Trait+FreshPostgreSQLDatabase.swift). When
// the variable is absent each case is a recorded skip, so CI without
// postgres stays green, or a failure when POSTGRES_TEST_REQUIRED is exactly 1.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC and the like) are published by
// SubstrateTypes / SubstrateKernel / SubstrateML; do not reimplement them here.
// ─────────────────────────────────────────────────────────────────

struct PostgreSQLBasicTests {

    func connectionString() -> String? {
        PostgreSQLTestDatabase.url
    }

    func makeStorage(_ cs: String) -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: cs, poolSize: 2)
        ))
    }

    func makeSchema(suffix: String = "test") -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "TestKit_\(suffix)",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "drawers_\(suffix)",
                    columns: [
                        .uuid("row_id"),
                        .bitmap("adjective"),
                        .bitmap("operational"),
                        .bitmap("provenance"),
                        .text("verbatim"),
                        .timestamp("captured_at")
                    ],
                    primaryKey: ["row_id"]
                )
            ]
        )
    }

    @Test(.freshPostgreSQLDatabase) func openAndSchemaVersion() async throws {
        guard let cs = connectionString() else { return }
        let storage = makeStorage(cs)
        let schema = makeSchema(suffix: "open_\(UUID().uuidString.prefix(8))")
        try await storage.open(schema: schema)
        let v = try await storage.currentSchemaVersion()
        #expect(v == 1)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func insertAndQuery() async throws {
        guard let cs = connectionString() else { return }
        let storage = makeStorage(cs)
        let suffix = "iq_\(UUID().uuidString.prefix(8))"
        let schema = makeSchema(suffix: suffix)
        try await storage.open(schema: schema)
        defer { Task { await storage.close() } }

        let rowID = UUID()
        let table = "drawers_\(suffix)"
        _ = try await storage.rowStore.insert(
            table: table,
            values: [
                "row_id": .uuid(rowID),
                "adjective": .bitmap(0x01),
                "operational": .bitmap(0x02),
                "provenance": .bitmap(0x04),
                "verbatim": .text("hello pg"),
                "captured_at": .timestamp(Date(timeIntervalSince1970: 1000))
            ]
        )
        let rows = try await storage.rowStore.query(
            table: table,
            where: .eq(Column(table: table, name: "row_id"), .uuid(rowID))
        )
        #expect(rows.count == 1)
        #expect(rows[0]["verbatim"] == .text("hello pg"))
    }
}
