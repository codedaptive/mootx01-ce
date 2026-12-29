// SQLiteCorruptAuditUUIDTests.swift
// SQLite fail-loud read-back of a corrupt audit event_id, by the strategy CorruptReadBackTests.swift describes.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher
import PersistenceKitTestSupport

// MARK: - Audit row UUID corruption

@Suite("SQLite fail-loud corrupt audit UUID read-back", .persistenceScratchDirectory)
struct SQLiteCorruptAuditUUIDTests {

    @Test("corrupt event_id in audit table throws corruptStoredValue")
    func corruptAuditEventIDThrows() async throws {
        let (storage, dbURL) = try corruptReadBackMakeStorage()
        try await storage.open(schema: SchemaDeclaration(
            kitID: "CorruptAuditTest", version: 1, tables: []
        ))

        let hlc = HLC(physicalTime: 1000, logicalCount: 1, nodeID: 1)
        let event = AuditEvent(
            estateUuid: UUID(),
            rowId: UUID(),
            hlc: hlc,
            verb: "store",
            beforeBitmaps: nil,
            afterBitmaps: (1, 2, 3),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: LatticeAnchor(udcCode: 0),
            actor: "test"
        )
        try await storage.auditLog.append(event)

        await storage.close()

        // Corrupt the event_id column with a non-UUID string.
        let corruptSQL = "UPDATE \"_storagekit_audit\" SET \"event_id\" = 'NOT-A-UUID'"
        try rawSQLFileExec(dbURL, corruptSQL)

        let storage2 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
        try await storage2.open(schema: SchemaDeclaration(
            kitID: "CorruptAuditTest", version: 1, tables: []
        ))

        // The corrupt event_id must surface as an error, not a random UUID.
        await #expect(throws: StorageError.corruptStoredValue(
            table: "_storagekit_audit",
            column: "event_id",
            storedText: "NOT-A-UUID"
        )) {
            _ = try await storage2.auditLog.iterate(after: nil, rowID: nil, limit: 100)
        }

        await storage2.close()
    }

    @Test("valid audit event round-trips correctly after fix")
    func validAuditEventRoundTrip() async throws {
        let (storage, _) = try corruptReadBackMakeStorage()
        try await storage.open(schema: SchemaDeclaration(
            kitID: "AuditRoundTrip", version: 1, tables: []
        ))

        let estateID = UUID()
        let rowID = UUID()
        let hlc = HLC(physicalTime: 1_700_000_000, logicalCount: 42, nodeID: 3)
        let event = AuditEvent(
            estateUuid: estateID,
            rowId: rowID,
            hlc: hlc,
            verb: "store",
            beforeBitmaps: nil,
            afterBitmaps: (10, 20, 30),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: LatticeAnchor(udcCode: 99),
            actor: "round-trip-actor"
        )
        try await storage.auditLog.append(event)

        let events = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 10)
        #expect(events.count == 1)
        #expect(events[0].estateUuid == estateID)
        #expect(events[0].rowId == rowID)
        #expect(events[0].verb == "store")
        #expect(events[0].actor == "round-trip-actor")

        await storage.close()
    }
}
