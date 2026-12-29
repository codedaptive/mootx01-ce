// ReplicationConformanceTests+CrossBackendAndGates.swift

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitReplication
import PersistenceKitTestSupport

extension ReplicationConformanceTests {
    // MARK: - §9.5 Cross-backend pair (InMemory → SQLite → fresh InMemory)

    /// §9.5 — Cross-backend: InMemory → SQLite → InMemory full trip.
    /// This is the primary use case for flush/hydrate: persist in-memory state
    /// to SQLite, then restore from SQLite into a fresh InMemory instance.
    @Test func crossBackendInMemoryToSQLiteToInMemory() async throws {
        let source = try await makeConformanceInMemory()
        let estateID = source.configuration.estateID
        let topicID = UUID()

        // Populate source with all data types.
        let itemID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: liveItemRow(
                id: itemID,
                adjectiveBitmap: 0b0110,
                payload: Data([0xCA, 0xFE]),
                metadata: Data(#"{"type":"cross_backend"}"#.utf8),
                capturedAt: Date(timeIntervalSince1970: 1_717_400_000)
            ),
            conflictColumns: ["id"]
        )

        let hlc = HLC(physicalTime: 5_000, logicalCount: 2, nodeID: 42)
        _ = try await source.rowStore.upsert(
            table: "events",
            values: conformanceEventRow(topicID: topicID, seq: 1, hlc: hlc, content: "cross-backend test"),
            conflictColumns: ["topic_id", "seq"]
        )

        let auditEvent = makeConformanceAuditEvent(rowId: itemID, estateID: estateID, physicalTime: 5_000)
        try await source.auditLog.append(auditEvent)

        // Flush to SQLite.
        let sqlite = try await makeConformanceSQLite()
        _ = try await StorageReplicator.flush(from: source, into: sqlite, schema: SyntheticSchema.declaration)

        // Hydrate fresh InMemory from SQLite.
        let restored = try await makeConformanceInMemory()
        _ = try await StorageReplicator.hydrate(into: restored, from: sqlite, schema: SyntheticSchema.declaration)

        // Verify all data types preserved.
        let restoredItems = try await restored.rowStore.query(table: "items", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(restoredItems.count == 1)
        #expect(restoredItems[0]["id"] == .uuid(itemID))
        #expect(restoredItems[0]["adjective_bitmap"] == .bitmap(0b0110))
        #expect(restoredItems[0]["payload"] == .blob(Data([0xCA, 0xFE])))
        // JSON round-trip: value preserved as blob (JSON bytes).
        if case .json(let data) = restoredItems[0]["metadata"] {
            #expect(String(data: data, encoding: .utf8) == #"{"type":"cross_backend"}"#)
        } else {
            Issue.record("metadata should be .json, got \(restoredItems[0]["metadata"] as Any)")
        }

        let restoredEvents = try await restored.rowStore.query(table: "events", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(restoredEvents.count == 1)
        #expect(restoredEvents[0]["topic_id"] == .uuid(topicID))
        #expect(restoredEvents[0]["seq"] == .int(1))
        #expect(restoredEvents[0]["content"] == .text("cross-backend test"))
        // HLC round-trip through SQLite must be bit-identical: stored as
        // Int64(bitPattern: hlc.packed) and recovered via HLC(packed:).
        #expect(restoredEvents[0]["hlc_stamp"] == .hlc(hlc), "HLC column must be bit-identical after SQLite round-trip")

        let restoredAudit = try await restored.auditLog.count()
        #expect(restoredAudit == 1)
    }

    // MARK: - §9 Schema gate

    /// Schema gate: replication refuses when kitIDs match but versions differ.
    @Test func schemaGateRejectsVersionMismatch() async throws {
        let sourceSchema = SchemaDeclaration(kitID: "Kit", version: 1, tables: [SyntheticSchema.itemsTable])
        let destSchema = SchemaDeclaration(kitID: "Kit", version: 2, tables: [SyntheticSchema.itemsTable])

        let source = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await source.open(schema: sourceSchema)

        let destination = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await destination.open(schema: destSchema)

        do {
            _ = try await StorageReplicator.replicate(
                from: source,
                to: destination,
                schema: sourceSchema
            )
            Issue.record("Should have thrown ReplicationError.schemaMismatch")
        } catch let error as ReplicationError {
            if case .schemaMismatch(let sv, let dv, _, _) = error {
                #expect(sv == 1)
                #expect(dv == 2)
            } else {
                Issue.record("Wrong error type: \(error)")
            }
        }
    }

    // MARK: - HLC watermark

    /// The ReplicationCursor's hlcWatermark tracks the maximum HLC seen
    /// across all rows and audit events during replication.
    @Test func hlcWatermarkTracksMaximum() async throws {
        let source = try await makeConformanceInMemory()
        let estateID = source.configuration.estateID
        let topicID = UUID()

        // Insert events with known HLCs.
        let hlcLow = HLC(physicalTime: 100, logicalCount: 0, nodeID: 0)
        let hlcHigh = HLC(physicalTime: 999, logicalCount: 0, nodeID: 0)

        _ = try await source.rowStore.upsert(
            table: "events",
            values: conformanceEventRow(topicID: topicID, seq: 1, hlc: hlcLow),
            conflictColumns: ["topic_id", "seq"]
        )
        _ = try await source.rowStore.upsert(
            table: "events",
            values: conformanceEventRow(topicID: topicID, seq: 2, hlc: hlcHigh),
            conflictColumns: ["topic_id", "seq"]
        )

        // Audit event with an even higher HLC.
        let hlcAuditMax = HLC(physicalTime: 2_000, logicalCount: 0, nodeID: 0)
        let auditEvent = AuditEvent(
            eventID: UUID(),
            estateUuid: estateID,
            rowId: UUID(),
            hlc: hlcAuditMax,
            verb: "capture",
            beforeBitmaps: nil,
            afterBitmaps: (0, 0, 0),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: LatticeAnchor(udcCode: 0, qidPointer: 0),
            actor: "test"
        )
        try await source.auditLog.append(auditEvent)

        let destination = try await makeConformanceInMemory()
        let cursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: SyntheticSchema.declaration
        )

        // Watermark must be the audit event's HLC (highest of all observed).
        #expect(cursor.hlcWatermark == hlcAuditMax)
    }

    // MARK: - Append-only table round-trip

    /// Append-only tables (appendOnly: true) must replicate correctly via
    /// upsert on composite PK (no UPDATE/DELETE semantics needed).
    @Test func appendOnlyTableReplicatesViaUpsert() async throws {
        let source = try await makeConformanceInMemory()
        let topicID = UUID()

        for seq in 1...3 {
            let hlc = HLC(physicalTime: Int64(seq) * 1_000, logicalCount: 0, nodeID: 1)
            _ = try await source.rowStore.upsert(
                table: "events",
                values: conformanceEventRow(topicID: topicID, seq: Int64(seq), hlc: hlc, content: "event \(seq)"),
                conflictColumns: ["topic_id", "seq"]
            )
        }

        let destination = try await makeConformanceInMemory()
        let cursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: SyntheticSchema.declaration
        )
        #expect(cursor.rowsWritten == 3)

        let destEvents = try await destination.rowStore.query(
            table: "events", where: nil, orderBy: [], limit: nil, offset: nil
        )
        #expect(destEvents.count == 3)
    }

    // MARK: - Empty estate

    /// Replicating an empty source produces zero rows and a nil watermark.
    @Test func emptySourceProducesEmptyCursor() async throws {
        let source = try await makeConformanceInMemory()
        let destination = try await makeConformanceInMemory()

        let cursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: SyntheticSchema.declaration
        )

        #expect(cursor.rowsWritten == 0)
        #expect(cursor.auditEventsWritten == 0)
        #expect(cursor.hlcWatermark == nil)
    }
}
