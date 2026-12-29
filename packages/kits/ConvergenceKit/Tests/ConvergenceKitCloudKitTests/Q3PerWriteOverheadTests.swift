// Q3 perf benchmark suite; the gate, methodology and run instructions are in CVK_ICLOUD_P4M5_PerfTests.swift.

@testable import ConvergenceKitCloudKitTestSupport

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - Q3: Per-write overhead (bottom half: OutboxStore.append path)

/// Q3 — Per-write overhead on the durable outbox append path.
///
/// Measures the bottom half of the write path (OutboxStore.append) separately
/// from the top half (observer → recordOutbound actor hop). The actor hop adds
/// ~1 async context-switch per write (immeasurable without a profiler; estimated
/// <1µs on M-series under low contention).
///
/// Two sub-cases:
///   (a) 1k writes to DISTINCT rows — no coalescing; each write is a single
///       storage query (no-existing-entry fast path) + 1 insert.
///   (b) 1k writes to ONE row — full coalescing; each write after the first is
///       a query + delete + insert (3 ops vs 2 ops for (a)).
///
/// Allocation notes (per-write, bottom half only):
///   - 1 OutboxEntry struct (stack-allocated)
///   - 1 UUID() (heap: 16 bytes)
///   - ISO8601DateFormatter().string: 1 Date alloc + 1 String alloc
///   - valuesData: pre-encoded, no per-write allocation in this test
///   - InMemoryStorage.rowStore.insert: 1 [String:TypedValue] dict copy
///   InMemoryStorage is an actor; each storage call is one actor hop.
///
/// Actor hops in the full write path (not captured here):
///   Observer fires on storage actor → crosses to CloudKitStateActor.recordOutbound
///   → OutboxStore.append (crosses back to storage actor) → debouncer.arm()
///   (on debouncer actor).
///   Total: 3 actor hops per write (storage → CKStateActor → storage → debouncer).
///   Each hop is ~1 µs under low contention on M-series. At 1k writes:
///   ~3ms actor-hop overhead, dominated by OutboxStore.append storage I/O.
@Suite("Q3: Per-write overhead — durable outbox bottom half",
       .serialized,
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_PERF_BENCH"] == "1",
                "Perf benchmark suite — run with MOOT_PERF_BENCH=1 or `make test-perf-bench`"))
struct Q3PerWriteOverheadTests {

    @Test("Q3a-MEASURE: 1k writes to distinct rows (no coalescing)")
    func perWriteOverhead1kDistinctRows() async throws {
        let storage = try await makeItemsStorage()
        let N = 1000

        // Pre-encode values once to isolate storage cost from encoding cost.
        let valuesData = try JSONEncoder().encode(
            SyncValueMap(["id": .text(UUID().uuidString), "title": .text("x"), "value": .int(1)])
        )

        let start = ContinuousClock.now
        for i in 0..<N {
            let entry = OutboxEntry(
                id: UUID(),
                tableName: "items",
                rowKey: UUID().uuidString,  // distinct per write — no coalescing
                event: .update,
                valuesData: valuesData,
                hlcWireBytes: Data(HLC(physicalTime: Int64(3_000_000 + i), logicalCount: 0, nodeID: 1).wireBytes),
                enqueuedAt: ISO8601DateFormatter().string(from: Date())
            )
            try await OutboxStore.append(entry: entry, to: storage)
        }
        let elapsed = ContinuousClock.now - start
        let ms = Double(elapsed.components.seconds) * 1000
                + Double(elapsed.components.attoseconds) / 1_000_000_000_000_000.0

        // Read with limit N so the count covers every entry. The default readBatch limit
        // is smaller than N, so the default would cap the count.
        let batchCount = try await OutboxStore.readBatch(from: storage, limit: N).count
        print("""
        [Q3a] 1k writes to DISTINCT rows (no coalescing):
          outbox count:         \(batchCount)
          total elapsed:        \(String(format: "%.2f", ms))ms
          per-write avg:        \(String(format: "%.3f", ms / Double(N)))ms  (≈\(String(format: "%.0f", ms * 1000 / Double(N)))µs)
          path:                 1× query (no-existing fast path) + 1× insert
          allocation per write: ~3 heap objects (UUID, Date, String enqueuedAt)
        """)

        #expect(batchCount == N, "distinct-row writes must each produce one outbox entry")
    }

    @Test("Q3b-MEASURE: 1k writes to same row (full coalescing path)")
    func perWriteOverheadCoalescing1k() async throws {
        let storage = try await makeItemsStorage()
        let N = 1000
        let rowKey = UUID().uuidString

        let valuesData = try JSONEncoder().encode(
            SyncValueMap(["id": .text(rowKey), "title": .text("x"), "value": .int(0)])
        )

        let start = ContinuousClock.now
        for i in 0..<N {
            let entry = OutboxEntry(
                id: UUID(),
                tableName: "items",
                rowKey: rowKey,
                event: .update,
                valuesData: valuesData,
                hlcWireBytes: Data(HLC(physicalTime: Int64(4_000_000 + i), logicalCount: 0, nodeID: 1).wireBytes),
                enqueuedAt: ISO8601DateFormatter().string(from: Date())
            )
            try await OutboxStore.append(entry: entry, to: storage)
        }
        let elapsed = ContinuousClock.now - start
        let ms = Double(elapsed.components.seconds) * 1000
                + Double(elapsed.components.attoseconds) / 1_000_000_000_000_000.0

        let batchCount = try await OutboxStore.readBatch(from: storage).count
        print("""
        [Q3b] 1k writes to SAME row (full coalescing):
          outbox count:         \(batchCount)  (expect 1)
          total elapsed:        \(String(format: "%.2f", ms))ms
          per-write avg:        \(String(format: "%.3f", ms / Double(N)))ms  (≈\(String(format: "%.0f", ms * 1000 / Double(N)))µs)
          path:                 1× query + 1× delete + 1× insert (3 ops)
          vs distinct-row path: 2 ops — coalescing adds 1 delete per write
        """)

        #expect(batchCount == 1, "1k writes to one row must coalesce to exactly 1 outbox entry")
    }

    @Test("Q3c-MEASURE: JSONEncoder cost per write (encoding is in the hot path)")
    func perWriteEncodingCost() async throws {
        // recordOutbound calls JSONEncoder().encode(SyncValueMap(stripped)) per write.
        // This test measures that cost in isolation.
        let N = 1000
        let values: [String: TypedValue] = [
            "id": .uuid(UUID()),
            "title": .text("the quick brown fox jumps over the lazy dog"),
            "value": .int(42)
        ]

        let start = ContinuousClock.now
        for _ in 0..<N {
            // Replicate the exact hot path from CloudKitStateActor.recordOutbound:
            // new JSONEncoder() is allocated per write (not pooled).
            _ = try JSONEncoder().encode(SyncValueMap(values))
        }
        let elapsed = ContinuousClock.now - start
        let ms = Double(elapsed.components.seconds) * 1000
                + Double(elapsed.components.attoseconds) / 1_000_000_000_000_000.0

        print("""
        [Q3c] JSONEncoder().encode(SyncValueMap) × \(N):
          total elapsed: \(String(format: "%.2f", ms))ms
          per-encode:    \(String(format: "%.3f", ms / Double(N)))ms  (≈\(String(format: "%.0f", ms * 1000 / Double(N)))µs)
          note: JSONEncoder() is allocated fresh each call — an encoder pool
                would amortize this, but the allocation is sub-µs on M-series.
        """)

        // No correctness assertion — this is a timing-only measurement.
        // A result > 1ms per encode would be anomalous and should trigger investigation.
        let perEncodeMs = ms / Double(N)
        #expect(perEncodeMs < 1.0, "per-encode must be under 1ms (sanity gate, not a perf target)")
    }
}
