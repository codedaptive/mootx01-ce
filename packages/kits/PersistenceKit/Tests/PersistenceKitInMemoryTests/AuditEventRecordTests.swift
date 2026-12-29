// AuditEventRecordTests.swift
//
// The in-memory audit log dedups on (eventID, hlc) with the full HLC value
// (SPEC I-6, C-5). The rows and why each pair would collide under a weaker
// key: Support/AuditDedupFixtures.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

struct AuditEventRecordTests {

    @Test(arguments: auditDedupRows)
    func auditDedupKey(_ row: AuditDedupRow) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: []))

        let eventIDs = [UUID(), UUID()]
        let estateID = UUID()
        let rowID = UUID()
        let events = row.events.map { event in
            AuditEvent(
                eventID: eventIDs[event.slot],
                estateUuid: estateID,
                rowId: rowID,
                hlc: event.hlc,
                verb: "capture",
                beforeBitmaps: nil,
                afterBitmaps: (1, 2, 4),
                beforeLatticeAnchor: nil,
                afterLatticeAnchor: LatticeAnchor(udcCode: 0),
                actor: "test"
            )
        }

        switch row.path {
        case .append:
            for event in events { try await storage.auditLog.append(event) }
        case .appendBatch:
            try await storage.auditLog.appendBatch(events)
        }

        let count = try await storage.auditLog.count()
        #expect(count == row.expectedCount)
    }
}
