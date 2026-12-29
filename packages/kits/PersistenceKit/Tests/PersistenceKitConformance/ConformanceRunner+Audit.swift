// ConformanceRunner+Audit.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Audit fixtures

    func auditFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.testSchema)
        defer { Task { await storage.close() } }

        let estateUuid = UUID()
        let rowA = UUID(), rowB = UUID()
        let anchor = LatticeAnchor(udcCode: 0)

        var events: [AuditEvent] = []
        for i in 0..<5 {
            let rowID: UUID = (i % 2 == 0) ? rowA : rowB
            let hlc = HLC(physicalTime: Int64(1_700_000_000 + i), logicalCount: 0, nodeID: 1)
            let after: (adjective: Int64, operational: Int64, provenance: Int64) = (Int64(i), 0, 0)
            let event = AuditEvent(
                eventID: UUID(),
                estateUuid: estateUuid,
                rowId: rowID,
                hlc: hlc,
                verb: "capture",
                beforeBitmaps: nil,
                afterBitmaps: after,
                beforeLatticeAnchor: nil,
                afterLatticeAnchor: anchor,
                actor: "test"
            )
            events.append(event)
        }

        try await storage.auditLog.appendBatch(events)
        let count = try await storage.auditLog.count()
        #expect(count == 5, "\(backendName): audit count after batch")

        // Idempotence: re-appending should not duplicate
        try await storage.auditLog.appendBatch(events)
        let countAfterReplay = try await storage.auditLog.count()
        #expect(countAfterReplay == 5, "\(backendName): audit idempotent on (eventID, hlc)")

        // Per-row events
        let rowAEvents = try await storage.auditLog.eventsForRow(rowA)
        #expect(rowAEvents.count == 3, "\(backendName): rowA has 3 events (i=0,2,4)")

        // HLC ordering
        for i in 0..<(rowAEvents.count - 1) {
            #expect(rowAEvents[i].hlc < rowAEvents[i + 1].hlc,
                    "\(backendName): events ordered by HLC")
        }

        // Iterate after cursor
        let mid = HLC(physicalTime: Int64(1_700_000_002), logicalCount: 0, nodeID: 1)
        let after = try await storage.auditLog.iterate(after: mid, rowID: nil, limit: 100)
        #expect(after.count == 2, "\(backendName): iterate after HLC=2 → events 3,4")
    }
}
