import PersistenceKitSQLiteTestSupport

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
import SQLCipher
import PersistenceKitTestSupport

@Suite(.persistenceScratchDirectory)
struct SQLiteBasicTests: SQLiteBasicFixtures {

    @Test func openAndSchemaVersion() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchema(version: 1))
        let v = try await storage.currentSchemaVersion()
        #expect(v == 1)
        await storage.close()
    }

    @Test func insertAndQuery() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchema())

        let rowID = UUID()
        _ = try await storage.rowStore.insert(
            table: "drawers",
            values: [
                "row_id": .uuid(rowID),
                "adjective": .bitmap(0x01),
                "operational": .bitmap(0x02),
                "provenance": .bitmap(0x04),
                "verbatim": .text("hello sqlite"),
                "captured_at": .timestamp(Date(timeIntervalSince1970: 1000))
            ]
        )
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .eq(Column(table: "drawers", name: "row_id"), .uuid(rowID))
        )
        #expect(rows.count == 1)
        if case .text(let s) = rows[0]["verbatim"] {
            #expect(s == "hello sqlite")
        } else {
            Issue.record("expected text verbatim")
        }
        await storage.close()
    }

    @Test func bitmaskPredicate() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchema())

        for bits: Int64 in [0x01, 0x03, 0x07, 0x0F] {
            _ = try await storage.rowStore.insert(
                table: "drawers",
                values: [
                    "row_id": .uuid(UUID()),
                    "adjective": .bitmap(bits),
                    "operational": .bitmap(0),
                    "provenance": .bitmap(0),
                    "verbatim": .text("row_\(bits)"),
                    "captured_at": .timestamp(Date())
                ]
            )
        }

        let allBit0 = try await storage.rowStore.count(
            table: "drawers",
            where: .bitmaskAll(Column(table: "drawers", name: "adjective"), mask: 0x01)
        )
        #expect(allBit0 == 4)

        let all0x07 = try await storage.rowStore.count(
            table: "drawers",
            where: .bitmaskAll(Column(table: "drawers", name: "adjective"), mask: 0x07)
        )
        #expect(all0x07 == 2)

        let none0xF0 = try await storage.rowStore.count(
            table: "drawers",
            where: .bitmaskNone(Column(table: "drawers", name: "adjective"), mask: 0xF0)
        )
        #expect(none0xF0 == 4)
        await storage.close()
    }

    @Test func auditAppendIdempotent() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchema())

        let event = AuditEvent(
            eventID: UUID(),
            estateUuid: UUID(),
            rowId: UUID(),
            hlc: HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1),
            verb: "capture",
            beforeBitmaps: nil,
            afterBitmaps: (1, 2, 4),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: LatticeAnchor(udcCode: 0),
            actor: "test"
        )

        try await storage.auditLog.append(event)
        try await storage.auditLog.append(event)
        try await storage.auditLog.append(event)

        let count = try await storage.auditLog.count()
        #expect(count == 1)
        await storage.close()
    }

    @Test func transactionCommit() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchema())

        try await storage.transaction { txn in
            _ = try await txn.rowStore.insert(
                table: "drawers",
                values: [
                    "row_id": .uuid(UUID()),
                    "adjective": .bitmap(0),
                    "operational": .bitmap(0),
                    "provenance": .bitmap(0),
                    "verbatim": .text("committed"),
                    "captured_at": .timestamp(Date())
                ]
            )
        }
        let count = try await storage.rowStore.count(table: "drawers", where: nil)
        #expect(count == 1)
        await storage.close()
    }

    @Test func transactionRollback() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchema())

        struct TestError: Error {}
        await #expect(throws: TestError.self) {
            try await storage.transaction { txn in
                _ = try await txn.rowStore.insert(
                    table: "drawers",
                    values: [
                        "row_id": .uuid(UUID()),
                        "adjective": .bitmap(0),
                        "operational": .bitmap(0),
                        "provenance": .bitmap(0),
                        "verbatim": .text("should rollback"),
                        "captured_at": .timestamp(Date())
                    ]
                )
                throw TestError()
            }
        }
        let count = try await storage.rowStore.count(table: "drawers", where: nil)
        #expect(count == 0, "rollback should leave no rows")
        await storage.close()
    }

    @Test func blobRoundtrip() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchema())
        let payload = Data([0xDE, 0xAD, 0xBE, 0xEF])
        try await storage.blobStore.put(key: "test/blob", bytes: payload)
        let retrieved = try await storage.blobStore.get(key: "test/blob")
        #expect(retrieved == payload)
        let exists = try await storage.blobStore.exists(key: "test/blob")
        #expect(exists)
        let size = try await storage.blobStore.size(key: "test/blob")
        #expect(size == 4)
        await storage.close()
    }

}
