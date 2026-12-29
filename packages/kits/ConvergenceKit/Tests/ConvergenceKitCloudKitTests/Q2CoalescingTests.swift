// Q2 perf benchmark suite; the gate, methodology and run instructions are in CVK_ICLOUD_P4M5_PerfTests.swift.

@testable import ConvergenceKitCloudKitTestSupport

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - Q2: Outbox coalescing under hot-row editing

/// Q2 — Coalescing: N rapid writes to one row → expect 1 outbox entry.
///
/// Drives `OutboxStore.append` directly (bypassing the observer path) so the
/// measurement is purely the coalescing storage cost, not the actor-hop delay.
///
/// Coalescing rule (OutboxStore+Coalescing.swift in ConvergenceKit): newest HLC wins; when a higher-HLC
/// entry replaces a lower-HLC one, column HLC maps are merged (not replaced).
/// After N appends to the same (table, row_key) with strictly ascending HLCs,
/// exactly 1 entry survives.
@Suite("Q2: Outbox coalescing under hot-row editing",
       .serialized,
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_PERF_BENCH"] == "1",
                "Perf benchmark suite — run with MOOT_PERF_BENCH=1 or `make test-perf-bench`"))
struct Q2CoalescingTests {

    @Test("Q2-MEASURE: 100 rapid writes to one row → 1 outbox entry + timing")
    func coalescingHundredWrites() async throws {
        let storage = try await makeItemsStorage()
        let rowKey = UUID().uuidString
        let N = 100

        let encoder = JSONEncoder()
        let baseValues: [String: TypedValue] = [
            "id":    .text(rowKey),
            "title": .text("draft"),
            "value": .int(0),
        ]
        let valuesData = try encoder.encode(SyncValueMap(baseValues))

        let start = ContinuousClock.now

        for i in 0..<N {
            let entry = OutboxEntry(
                id: UUID(),
                tableName: "items",
                rowKey: rowKey,
                event: .update,
                valuesData: valuesData,
                // Strictly ascending HLCs ensure each write is "newer".
                hlcWireBytes: Data(HLC(physicalTime: Int64(1_000_000 + i), logicalCount: 0, nodeID: 1).wireBytes),
                enqueuedAt: ISO8601DateFormatter().string(from: Date())
            )
            try await OutboxStore.append(entry: entry, to: storage)
        }

        let elapsed = ContinuousClock.now - start
        let ms = Double(elapsed.components.seconds) * 1000
                + Double(elapsed.components.attoseconds) / 1_000_000_000_000_000.0
        let batch = try await OutboxStore.readBatch(from: storage)

        print("""
        [Q2-COALESCE] \(N) writes to one row:
          outbox entries surviving: \(batch.count)  (expect 1)
          total elapsed:            \(String(format: "%.2f", ms))ms
          per-append (total/N):     \(String(format: "%.3f", ms / Double(N)))ms
          coalescing overhead:      ~\(N - 1) delete+insert pairs in storage
        """)

        #expect(batch.count == 1, "100 writes to one row must coalesce to exactly 1 outbox entry")
        let survivingOrdinal = batch.first.flatMap { try? HLC(wireBytes: [UInt8]($0.hlcWireBytes)) }?.physicalTime
        #expect(survivingOrdinal == Int64(1_000_000 + N - 1),
                "surviving entry must be the newest (highest HLC)")
    }

    @Test("Q2-MEASURE: 1000 rapid writes to one row → 1 outbox entry (stress)")
    func coalescingThousandWrites() async throws {
        let storage = try await makeItemsStorage()
        let rowKey = UUID().uuidString
        let N = 1000

        let valuesData = try JSONEncoder().encode(SyncValueMap(["id": .text(rowKey), "title": .text("x"), "value": .int(0)]))

        let start = ContinuousClock.now
        for i in 0..<N {
            let entry = OutboxEntry(
                id: UUID(),
                tableName: "items",
                rowKey: rowKey,
                event: .update,
                valuesData: valuesData,
                hlcWireBytes: Data(HLC(physicalTime: Int64(2_000_000 + i), logicalCount: 0, nodeID: 1).wireBytes),
                enqueuedAt: ISO8601DateFormatter().string(from: Date())
            )
            try await OutboxStore.append(entry: entry, to: storage)
        }
        let elapsed = ContinuousClock.now - start
        let ms = Double(elapsed.components.seconds) * 1000
                + Double(elapsed.components.attoseconds) / 1_000_000_000_000_000.0

        let batch = try await OutboxStore.readBatch(from: storage)
        print("""
        [Q2-COALESCE-1K] \(N) writes to one row:
          outbox entries surviving: \(batch.count)  (expect 1)
          total elapsed:            \(String(format: "%.2f", ms))ms
          per-append (total/N):     \(String(format: "%.3f", ms / Double(N)))ms
        """)

        #expect(batch.count == 1, "1000 writes to one row must coalesce to exactly 1 outbox entry")
    }
}
