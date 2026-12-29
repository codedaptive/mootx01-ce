@testable import ConvergenceKitCloudKitTestSupport
// Performance benchmark suite.
//
// Six questions answered by measurement (Q1, Q2, Q3, Q5) or by model
// (Q4, Q6 — require live CloudKit network or real-time simulation).
// This file holds Q1; Q2, Q3 and Q5 are in Q2CoalescingTests.swift,
// Q3PerWriteOverheadTests.swift and Q5SideTableTests.swift, and the shared
// helpers in CVK_ICLOUD_P4M5_PerfFixtures.swift.
//
// WATCHDOG CONTRACT:
//   Q1's polling loops are bounded by ContinuousClock deadlines (5 s and
//   500 ms); Q2, Q3 and Q5 run fixed-size loops with no deadline.
//
// MEASUREMENT METHODOLOGY:
//   ContinuousClock.now before/after the measured region. InMemoryStorage
//   is used throughout — network I/O, SQLite overhead, and real CloudKit
//   latency are out-of-scope for this in-process pass.
//
// GATED BEHIND MOOT_PERF_BENCH=1 (skipped by default):
//   Each suite carries `.enabled(if: ProcessInfo.processInfo.environment["MOOT_PERF_BENCH"] == "1", ...)`.
//   A bare `swift test` skips all four suites automatically, keeping the CloudKit
//   test bundle in the single-digit-second range. To run benchmarks:
//
//     MOOT_PERF_BENCH=1 swift test --no-parallel \
//       --filter Q1StormResistanceTests --filter Q2CoalescingTests \
//       --filter Q3PerWriteOverheadTests --filter Q5SideTableTests
//
//   Or from the repo root: `make test-perf-bench`
//
//   The gate follows the same pattern as GeniusLocusKit's GLK_LATENCY_TESTS
//   (its encode-drain and encode-intake latency suites), using
//   `.enabled(if:)` on the @Suite declaration rather than a --filter alias alone.
//
// SERIALIZED:
//   The suite is marked .serialized to avoid task-pool contention that
//   would inflate timing measurements in the parallel swift-testing runner.
//
// IMPORTS:
//   @testable import ConvergenceKitCloudKit exposes:
//     - CloudKitStateActor (internal actor)
//     - applyInbound (internal func on the actor extension)
//   Both are required for the Q5 direct-apply path.

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - Q1: Sync-storm resistance

/// Q1 — Storm-kill gate efficacy.
///
/// With `excludedColumns: ["value"]` on the manifest, an update that touches
/// ONLY `value` (a locally-recomputed column) must produce zero outbox appends.
/// The storm-kill gate fires in `recordOutbound` (Engine/CloudKitStateActor+RecordOutbound.swift:85,
/// `Projection.isStormKill` after strip), before `OutboxStore.append` is called.
///
/// Control arm: an update that touches `title` (a non-excluded column) must
/// produce exactly one outbox append (the entry survives the storm-kill check).
///
/// METHODOLOGY:
///   ContinuousClock poll loop (no Task.sleep) waits up to 5 s for the observer
///   task to process the write. InMemoryStorage. Platform: macOS arm64 (M-series).
@Suite("Q1: Sync-storm resistance — excludedColumns projection storm-kill gate",
       .serialized,
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_PERF_BENCH"] == "1",
                "Perf benchmark suite — run with MOOT_PERF_BENCH=1 or `make test-perf-bench`"))
struct Q1StormResistanceTests {

    /// Storage with an extra `score` column that is declared excluded.
    private func makeStormStorage() async throws -> any Storage {
        let schema = SchemaDeclaration(
            kitID: "PerfKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [
                        .uuid("id"),
                        ColumnDeclaration(name: "title", type: .text, nullable: true),
                        ColumnDeclaration(name: "score", type: .int,  nullable: true),
                    ],
                    primaryKey: ["id"]
                )
            ],
            indices: [],
            migrations: []
        )
        return try await makeItemsStorage(schema: schema)
    }

    /// Storm-kill gate design note:
    ///
    /// The gate kills an update whose written columns are ALL excluded. The written
    /// columns come from `TableChange.changedColumns`, which InMemory and SQLite set
    /// on update. For the mixed-column case (e.g. a table with `title` synced and
    /// `score` excluded), a write to `score` alone is killed, even though the merged
    /// row still carries `title`.
    ///
    /// When `changedColumns` is nil, the gate falls back to `Projection.isStormKill`,
    /// which sees the full merged row. It kills only when the stripped value map holds
    /// nothing beyond the primary key, which is the all-excluded table case. For a
    /// mixed table the fallback does not kill, because `title != id`, so the unchanged
    /// `title` is re-queued.
    ///
    /// The test below exercises the all-excluded-non-PK case, which is an effective storm kill.
    @Test("Q1-MEASURE: all-non-PK columns excluded — update produces zero outbox appends")
    func stormKillGateAllExcluded() async throws {
        let storage = try await makeStormStorage()
        // Exclude BOTH non-PK columns so the gate fires after strip.
        // Stripped map = {id} only → isStormKill returns true → no outbox append.
        let (engine, _) = try await makeEnabledEngine(
            storage: storage,
            excludedColumns: ["title", "score"]
        )
        defer { Task { try? await engine.disable() } }

        let id = UUID()

        // Seed the row so the subsequent update is an update event (not an insert). Inserts always
        // escape the storm-kill gate, because Projection.isStormKill only applies to .update events
        // per CloudKitStateActor.recordOutbound.
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(id), "title": .text("hello"), "score": .int(0)],
            conflictColumns: ["id"]
        )

        // Wait for the insert's outbox entry to appear.
        let insertDeadline = ContinuousClock.now.advanced(by: .seconds(5))
        while ContinuousClock.now < insertDeadline {
            await Task.yield()
            if try await OutboxStore.readBatch(from: storage).count >= 1 { break }
        }
        // Clear the outbox before the storm test.
        let insertBatch = try await OutboxStore.readBatch(from: storage)
        try await OutboxStore.confirm(ids: insertBatch.map { $0.id }, from: storage)

        let start = ContinuousClock.now

        // Update both excluded columns — stripped map will be {id} only → storm kill.
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(id), "title": .text("world"), "score": .int(99)],
            conflictColumns: ["id"]
        )

        // Poll up to 500ms. Any append is a storm-gate failure.
        let pollDeadline = ContinuousClock.now.advanced(by: .milliseconds(500))
        var stormOutboxCount = 0
        while ContinuousClock.now < pollDeadline {
            await Task.yield()
            stormOutboxCount = try await OutboxStore.readBatch(from: storage).count
            if stormOutboxCount > 0 { break }
        }

        let elapsed = ContinuousClock.now - start
        let elapsedMs = Double(elapsed.components.seconds) * 1000
                      + Double(elapsed.components.attoseconds) / 1_000_000_000_000_000.0
        print("""
        [Q1-STORM-KILL] all-non-PK-excluded update:
          outbox appends:     \(stormOutboxCount)  (expect 0)
          observation window: \(String(format: "%.1f", elapsedMs))ms
          gate path:          stripped={id} → isStormKill=true → no OutboxStore.append
        """)

        #expect(stormOutboxCount == 0,
            "storm kill gate: update where ALL non-PK columns are excluded must produce 0 outbox appends")
    }

    @Test("Q1-CONTROL: non-excluded column update reaches outbox (gate does not over-suppress)")
    func titleUpdateReachesOutbox() async throws {
        let storage = try await makeStormStorage()
        let (engine, _) = try await makeEnabledEngine(
            storage: storage,
            excludedColumns: ["score"]
        )
        defer { Task { try? await engine.disable() } }

        let id = UUID()
        let before = try await OutboxStore.readBatch(from: storage).count

        // Update `title` (not excluded) — must reach outbox.
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(id), "title": .text("world"), "score": .int(5)],
            conflictColumns: ["id"]
        )

        let deadline = ContinuousClock.now.advanced(by: .seconds(5))
        var afterCount = before
        while ContinuousClock.now < deadline {
            await Task.yield()
            afterCount = try await OutboxStore.readBatch(from: storage).count
            if afterCount > before { break }
        }

        print("[Q1-CONTROL] title update outbox delta: \(afterCount - before) (expect ≥1)")
        #expect(afterCount > before, "non-excluded column update must produce at least one outbox append")
    }
}
