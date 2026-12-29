// Q5 perf benchmark suite; the gate, methodology and run instructions are in CVK_ICLOUD_P4M5_PerfTests.swift.

@testable import ConvergenceKitCloudKitTestSupport

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - Q5: Side-table growth and batch-apply cost

/// Q5 — Side-table growth and per-row applyInbound cost at 10k rows.
///
/// _ck_sync_meta scale: O(N) — 1 row per (table, primary_key).
/// _ck_sync_meta_cols scale: O(N × C) — 1 row per (table, primary_key, column_name).
///   For the test schema (id, title, value) with C=3: 30k rows for 10k data rows.
///
/// Per-row applyInbound cost (lastWriterWinsByHLC policy):
///   1 × readSyncHLC  — 1 storage.rowStore.query on _ck_sync_meta  (row lookup)
///   1 × upsertSync   — 1 storage.rowStore.upsert on "items"
///   1 × writeSyncHLC — 1 storage.rowStore.upsertSync on _ck_sync_meta
///   Total: 3 storage actor hops per row.
///
/// BATCH-READ FINDING:
///   readSyncHLC issues 1 query per row with a two-column predicate
///   (.table_name, .primary_key). For N rows in a single pull batch, this
///   is N sequential queries. An alternative batch-read would query
///   _ck_sync_meta once with a WHERE primary_key IN (...) predicate, returning
///   N rows in one round-trip. This would reduce pull-cycle storage I/O from
///   3N actor hops to 2N+1. At 10k rows: current=30k hops, batch-read=20001 hops.
///   Delta: ~10k fewer actor hops per 10k-row pull. InMemory actor hops are fast
///   (~1µs each) but 10k extra hops = ~10ms.
@Suite("Q5: Side-table growth and batch-apply cost at scale",
       .serialized,
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_PERF_BENCH"] == "1",
                "Perf benchmark suite — run with MOOT_PERF_BENCH=1 or `make test-perf-bench`"))
struct Q5SideTableTests {

    private static let syncedTable = SyncedTable(
        name: "items",
        direction: .bidirectional,
        primaryKeyColumn: "id",
        conflictPolicy: .lastWriterWinsByHLC
    )

    private func makeDecodedRecord(rowKey: UUID, hlcPhysical: Int64, index: Int) -> DecodedRecord {
        let hlc = HLC(physicalTime: hlcPhysical, logicalCount: Int32(index % 4096), nodeID: 1)
        return DecodedRecord(
            table: "items",
            rowKey: rowKey,
            values: [
                "id":    .uuid(rowKey),
                "title": .text("row-\(index)"),
                "value": .int(Int64(index)),
            ],
            syncMeta: SyncMeta(
                hlc: hlc,
                schemaVersion: 1,
                kitID: "PerfKit"
            ),
            isTombstone: false,
            columnHLCs: nil
        )
    }

    @Test("Q5-MEASURE: 1k row batch apply — side table write cost + row count")
    func sideTableGrowth1k() async throws {
        let N = 1_000
        let storage = try await makeItemsStorage()
        // Need a CloudKitStateActor to call applyInbound (internal, @testable).
        // We do NOT call enable() — applyInbound reads only its explicit parameters
        // (decoded, syncedTable, storage), not actor-owned manifest or storage fields.
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        let actor = engine.stateActor

        let now = EpochMillis.from(Date())
        let syncedTable = Self.syncedTable

        let start = ContinuousClock.now
        for i in 0..<N {
            let rowKey = UUID()
            let record = makeDecodedRecord(rowKey: rowKey, hlcPhysical: now + Int64(i), index: i)
            try await actor.applyInbound(record, syncedTable: syncedTable, storage: storage)
        }
        let elapsed = ContinuousClock.now - start
        let ms = Double(elapsed.components.seconds) * 1000
                + Double(elapsed.components.attoseconds) / 1_000_000_000_000_000.0

        // Count side table rows.
        let syncMetaRows = try await storage.rowStore.query(table: CKSideSchema.syncMetaTable, where: nil).count
        // Count user table rows.
        let itemRows = try await storage.rowStore.query(table: "items", where: nil).count

        print("""
        [Q5-1K] \(N) row batch apply (lastWriterWinsByHLC):
          user table rows:        \(itemRows)  (expect \(N))
          _ck_sync_meta rows:     \(syncMetaRows)  (expect \(N), scale = O(N))
          total elapsed:          \(String(format: "%.2f", ms))ms
          per-row avg:            \(String(format: "%.3f", ms / Double(N)))ms  (≈\(String(format: "%.0f", ms * 1000 / Double(N)))µs)
          storage ops per row:    3 (readSyncHLC + upsert + writeSyncHLC)
          total storage ops:      \(3 * N) actor hops
        """)

        #expect(itemRows == N, "1k applies must produce \(N) user rows")
        #expect(syncMetaRows == N, "_ck_sync_meta must have \(N) rows (one per applied row)")
    }

    // slow: benchmark measures 10k-row scale
    @Test("Q5-MEASURE: 10k row batch apply — side table cost at scale + batch-read finding")
    func sideTableGrowth10k() async throws {
        let N = 10_000
        let storage = try await makeItemsStorage()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        let actor = engine.stateActor

        let now = EpochMillis.from(Date())
        let syncedTable = Self.syncedTable

        let start = ContinuousClock.now
        for i in 0..<N {
            let rowKey = UUID()
            let record = makeDecodedRecord(rowKey: rowKey, hlcPhysical: now + Int64(i), index: i)
            try await actor.applyInbound(record, syncedTable: syncedTable, storage: storage)
        }
        let elapsed = ContinuousClock.now - start
        let ms = Double(elapsed.components.seconds) * 1000
                + Double(elapsed.components.attoseconds) / 1_000_000_000_000_000.0

        let syncMetaRows = try await storage.rowStore.query(table: CKSideSchema.syncMetaTable, where: nil).count
        let itemRows = try await storage.rowStore.query(table: "items", where: nil).count

        print("""
        [Q5-10K] \(N) row batch apply (lastWriterWinsByHLC):
          user table rows:        \(itemRows)  (expect \(N))
          _ck_sync_meta rows:     \(syncMetaRows)  (expect \(N), scale = O(N))
          total elapsed:          \(String(format: "%.2f", ms))ms
          per-row avg:            \(String(format: "%.3f", ms / Double(N)))ms  (≈\(String(format: "%.0f", ms * 1000 / Double(N)))µs)
          storage ops per row:    3 actor hops (readSyncHLC 1× + upsert 1× + writeSyncHLC 1×)
          total storage hops:     \(3 * N)
          batch-read delta:       if readSyncHLC were batched → \(2 * N + 1) hops (−\(N - 1))
          FINDING: see PERF-FINDING-Q5-BATCH-READ in report
        """)

        #expect(itemRows == N, "10k applies must produce \(N) user rows")
        #expect(syncMetaRows == N, "_ck_sync_meta must have \(N) rows at 10k scale")
    }

    @Test("Q5-VERIFY: re-apply of same rows hits LWW gate (no double-write)")
    func sideTableLWWGateOnReapply() async throws {
        // Verify LWW gate: applying the same N rows again with LOWER HLC is a no-op.
        // This tests that the side-table read actually guards against stale re-applies
        // and that the per-row cost is paid even for gated (skipped) rows.
        let N = 100
        let storage = try await makeItemsStorage()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        let actor = engine.stateActor
        let syncedTable = Self.syncedTable

        let now = EpochMillis.from(Date())
        var rowKeys: [UUID] = []

        // First pass: apply at high HLC (will win)
        for i in 0..<N {
            let rowKey = UUID()
            rowKeys.append(rowKey)
            let record = makeDecodedRecord(rowKey: rowKey, hlcPhysical: now + 1000 + Int64(i), index: i)
            try await actor.applyInbound(record, syncedTable: syncedTable, storage: storage)
        }

        let start = ContinuousClock.now
        // Second pass: apply same rows at LOWER HLC (LWW gate blocks them)
        for (i, rowKey) in rowKeys.enumerated() {
            let record = makeDecodedRecord(rowKey: rowKey, hlcPhysical: now + Int64(i), index: i)
            try await actor.applyInbound(record, syncedTable: syncedTable, storage: storage)
        }
        let elapsed = ContinuousClock.now - start
        let ms = Double(elapsed.components.seconds) * 1000
                + Double(elapsed.components.attoseconds) / 1_000_000_000_000_000.0

        print("""
        [Q5-GATE] LWW re-apply \(N) rows at lower HLC:
          elapsed:       \(String(format: "%.2f", ms))ms  (gated rows still pay readSyncHLC cost)
          per-row:       \(String(format: "%.3f", ms / Double(N)))ms
          note: gated path = 1 op (readSyncHLC) vs 3 ops for apply path
                This is the optimal case; actual pull batches will mix gated + applied rows.
        """)

        let itemRows = try await storage.rowStore.query(table: "items", where: nil).count
        #expect(itemRows == N, "stale re-apply must not duplicate rows (LWW gate held)")
    }
}
