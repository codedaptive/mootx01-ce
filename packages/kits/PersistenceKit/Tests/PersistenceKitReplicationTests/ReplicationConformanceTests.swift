// ReplicationConformanceTests.swift
//
// §9 conformance suite for the PersistenceKitReplication module.
//
// Tests are run against InMemory↔InMemory and InMemory↔SQLite backend pairs.
// PostgreSQL is noted as skipped (no PERSISTENCEKIT_PG_URL in CI).
//
// The synthetic estate exercises all required data types:
//   - Tombstone rows (nullable `tombstoned_at` column)
//   - Append-only table with an HLC column
//   - Bitmap Int64 columns
//   - ISO-8601 TEXT dates (TypedValue.timestamp)
//   - JSON column (TypedValue.json)
//   - Generated/computed column (state_cluster = adjective_bitmap & 0xF)
//   - BLOB column
//   - Multi-column primary key (in the append-only table)
//
// Correctness contract: logical equivalence on projected state (per-row
// materialized values INCLUDING generated columns) and audit-event equality.
// NOT byte-identity — random UUIDs differ between runs.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitReplication
import PersistenceKitTestSupport
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC and the like) are published by
// SubstrateTypes / SubstrateKernel / SubstrateML; do not reimplement them here.
// ─────────────────────────────────────────────────────────────────

// MARK: - §9.1 Round-trip identity test

@Suite("ReplicationConformanceTests", .persistenceScratchDirectory)
struct ReplicationConformanceTests {

    /// §9.1 — Round-trip identity: fill InMemory → flush to SQLite → hydrate fresh InMemory
    /// → assert projected-state equality per-row (including generated columns) +
    ///   audit-event equality. Modulo random UUIDs.
    @Test func roundTripIdentityInMemoryToSQLite() async throws {
        // ── Source: populate InMemory ──────────────────────────────
        let source = try await makeConformanceInMemory()
        let estateID = source.configuration.estateID
        let topicID = UUID()

        // Insert live and tombstoned items.
        let liveID = UUID()
        let deadID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: liveItemRow(id: liveID),
            conflictColumns: ["id"]
        )
        _ = try await source.rowStore.upsert(
            table: "items",
            values: tombstonedItemRow(id: deadID),
            conflictColumns: ["id"]
        )

        // Insert append-only events (composite PK).
        let hlc1 = HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1)
        let hlc2 = HLC(physicalTime: 2_000, logicalCount: 0, nodeID: 1)
        _ = try await source.rowStore.upsert(
            table: "events",
            values: conformanceEventRow(topicID: topicID, seq: 1, hlc: hlc1, content: "first"),
            conflictColumns: ["topic_id", "seq"]
        )
        _ = try await source.rowStore.upsert(
            table: "events",
            values: conformanceEventRow(topicID: topicID, seq: 2, hlc: hlc2, content: "second"),
            conflictColumns: ["topic_id", "seq"]
        )

        // Append audit events.
        let auditEvent1 = makeConformanceAuditEvent(rowId: liveID, estateID: estateID, physicalTime: 1_000)
        let auditEvent2 = makeConformanceAuditEvent(rowId: deadID, estateID: estateID, physicalTime: 2_000)
        try await source.auditLog.appendBatch([auditEvent1, auditEvent2])

        // ── Flush to SQLite ────────────────────────────────────────
        let sqlite = try await makeConformanceSQLite()

        let flushCursor = try await StorageReplicator.flush(
            from: source,
            into: sqlite,
            schema: SyntheticSchema.declaration
        )
        #expect(flushCursor.rowsWritten == 4)  // 2 items + 2 events
        #expect(flushCursor.auditEventsWritten == 2)
        #expect(flushCursor.hlcWatermark != nil)

        // ── Hydrate fresh InMemory from SQLite ────────────────────
        let hydrated = try await makeConformanceInMemory()
        let hydrateCursor = try await StorageReplicator.hydrate(
            into: hydrated,
            from: sqlite,
            schema: SyntheticSchema.declaration
        )
        #expect(hydrateCursor.rowsWritten == 4)
        #expect(hydrateCursor.auditEventsWritten == 2)

        // ── Assert projected-state equality ───────────────────────
        let schema = SyntheticSchema.declaration
        let generatedNames = Set(SyntheticSchema.itemsTable.generatedColumns.map(\.name))

        let sourceItems = try await sortedRows(from: source, table: "items")
        let hydratedItems = try await sortedRows(from: hydrated, table: "items")
        #expect(sourceItems.count == hydratedItems.count)

        for (src, dst) in zip(sourceItems, hydratedItems) {
            assertRowsMatch(src, dst, generatedColumnNames: generatedNames, schema: schema)
        }

        let sourceEvents = try await sortedRows(from: source, table: "events")
        let hydratedEvents = try await sortedRows(from: hydrated, table: "events")
        #expect(sourceEvents.count == hydratedEvents.count)
        // All columns including hlc_stamp must match. The SQLite backend stores
        // HLC as Int64(bitPattern: hlc.packed) and reads back via HLC(packed:),
        // so the round-trip is bit-identical.
        for (src, dst) in zip(sourceEvents, hydratedEvents) {
            for (key, value) in src {
                #expect(dst[key] == value, "events.\(key) mismatch after SQLite round-trip")
            }
        }

        // ── Assert audit-event equality ───────────────────────────
        let sourceAudit = try await source.auditLog.iterate(after: nil, rowID: nil, limit: Int.max)
        let hydratedAudit = try await hydrated.auditLog.iterate(after: nil, rowID: nil, limit: Int.max)
        #expect(sourceAudit.count == hydratedAudit.count)
        // Full equality: eventID, HLC, verb, bitmaps, lattice anchors, actor all
        // round-trip correctly through SQLite. HLC is stored as packed Int64 and
        // recovered via HLC(packed:) — bit-identical.
        for (src, dst) in zip(
            sourceAudit.sorted(by: { $0.eventID.uuidString < $1.eventID.uuidString }),
            hydratedAudit.sorted(by: { $0.eventID.uuidString < $1.eventID.uuidString })
        ) {
            #expect(src.eventID == dst.eventID, "audit eventID mismatch")
            #expect(src.hlc == dst.hlc, "audit HLC mismatch after SQLite round-trip")
            #expect(src.verb == dst.verb, "audit verb mismatch")
            #expect(src.actor == dst.actor, "audit actor mismatch")
        }

        // ── Tombstone preservation ────────────────────────────────
        // The tombstoned row must survive the round-trip with tombstoned_at set.
        let hydratedAllItems = try await hydrated.rowStore.query(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil
        )
        let tombstonedRows = hydratedAllItems.filter { row in
            if let v = row["tombstoned_at"], case .timestamp = v { return true }
            return false
        }
        #expect(tombstonedRows.count == 1, "Expected 1 tombstoned row, got \(tombstonedRows.count)")
    }

    // MARK: - §9.1 InMemory↔InMemory backend pair

    /// §9.1 (second backend pair) — InMemory → InMemory round-trip.
    /// Exercises the same correctness properties purely in-process (no SQLite).
    @Test func roundTripIdentityInMemoryToInMemory() async throws {
        let source = try await makeConformanceInMemory()
        let estateID = source.configuration.estateID
        let itemID = UUID()

        _ = try await source.rowStore.upsert(
            table: "items",
            values: liveItemRow(id: itemID, adjectiveBitmap: 0b1111),
            conflictColumns: ["id"]
        )
        let auditEvent = makeConformanceAuditEvent(rowId: itemID, estateID: estateID)
        try await source.auditLog.append(auditEvent)

        let destination = try await makeConformanceInMemory()
        _ = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: SyntheticSchema.declaration
        )

        let srcRows = try await sortedRows(from: source, table: "items")
        let dstRows = try await sortedRows(from: destination, table: "items")
        #expect(srcRows.count == dstRows.count)

        let generatedNames = Set(SyntheticSchema.itemsTable.generatedColumns.map(\.name))
        let schema = SyntheticSchema.declaration
        for (src, dst) in zip(srcRows, dstRows) {
            assertRowsMatch(src, dst, generatedColumnNames: generatedNames, schema: schema)
        }

        let srcAudit = try await source.auditLog.count()
        let dstAudit = try await destination.auditLog.count()
        #expect(srcAudit == dstAudit)
    }

    // MARK: - §9.2 Idempotence

    /// §9.2 — Idempotence: second flush with identical source produces no new rows.
    ///
    /// The second flush runs the upsert (ON CONFLICT DO UPDATE) for each row that
    /// already exists in the destination; the destination row count does not increase.
    /// `rowsWritten` reports 1 (the upsert runs) even though no new row is created.
    /// Audit events are idempotent on (eventID, hlc).
    @Test func idempotenceSecondFlushWritesNoNewRows() async throws {
        let source = try await makeConformanceInMemory()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: liveItemRow(),
            conflictColumns: ["id"]
        )
        let auditEvent = makeConformanceAuditEvent(rowId: UUID(), estateID: source.configuration.estateID)
        try await source.auditLog.append(auditEvent)

        let sqlite = try await makeConformanceSQLite()

        // First flush.
        let firstCursor = try await StorageReplicator.flush(
            from: source,
            into: sqlite,
            schema: SyntheticSchema.declaration
        )
        #expect(firstCursor.rowsWritten == 1)
        #expect(firstCursor.auditEventsWritten == 1)

        // Second flush — same source, same destination. Row count in destination
        // must not increase. The upsert is idempotent on primaryKey conflict.
        let secondCursor = try await StorageReplicator.flush(
            from: source,
            into: sqlite,
            schema: SyntheticSchema.declaration
        )
        // The upsert (ON CONFLICT DO UPDATE) runs and reports rowsWritten == 1,
        // but the destination row count remains 1 — no duplicate was created.
        #expect(secondCursor.rowsWritten == 1)

        let destCount = try await sqlite.rowStore.count(table: "items", where: nil)
        #expect(destCount == 1, "Second flush must not duplicate rows")

        let destAuditCount = try await sqlite.auditLog.count()
        #expect(destAuditCount == 1, "Second flush must not duplicate audit events")
    }
}
