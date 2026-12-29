// RecallLatencyBenchTests.swift
// One suite, one behaviour (rows read by recall on a 1,040-drawer estate), 161 lines: stays whole under the small-files rule (tests under 300).
import Testing
import Foundation
import PersistenceKit
@testable import LocusKit

/// Recall work-bound bench for the Locus lane.
///
/// Measures drawers rows returned by storage during recall on a 1,040-drawer
/// SQLite estate (the MemPalace reference size). Three scenarios:
///   1. `.structured` recall without a content predicate
///   2. `.full` recall (a bounded scan plus a candidate body read)
///   3. `.structured` recall with explicit `limit = 20` (paged results)
/// Structured results carry no content; tied bodies are read as ordering keys.
///
/// None of the scenarios set `traceLimit`, so no recall-trace rows are
/// written. Uses the public `estate.recall(_:now:)` → drain-all path so the
/// bench covers the complete hot path including RecallStream pagination.
/// Returned-row counts bound these drawer reads independently of machine load;
/// wall-clock gates can fail under contention. Printed timings are informational only.
@Suite("Recall lane latency bench — 1,040-drawer estate", .scratchDirectory)
struct RecallLatencyBenchTests {

    private static let drawerCount = 1040

    /// Build a 1,040-drawer SQLite estate with reads measured only when requested.
    private func makeLargeEstate() async throws -> (Estate, RecallCountingStorage) {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-latency-bench-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        let storage = RecallCountingStorage(TestStorage.sqlite(path))
        let estate = try await Estate.create(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "bench-owner"),
            now: TestInstant.now
        )
        let frames = (0..<Self.drawerCount).map { i in
            CaptureFrame(
                content: "bench-content-\(i)",
                channel: .typed,
                room: "bench-room",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "bench-agent",
                embeddingModelID: "minilm-v6"
            )
        }
        // Keep the 1,040-drawer recall workload, but file its setup in one source
        // transaction; none of these benchmarks measures per-drawer capture.
        _ = try await estate.captureBatch(frames, now: Date(timeIntervalSince1970: 1_700_000_000))
        return (estate, storage)
    }

    /// Drain a RecallStream into a flat array.
    private func drain(_ stream: RecallStream) async -> [Drawer] {
        var rows: [Drawer] = []
        for await page in stream { rows.append(contentsOf: page.rows) }
        return rows
    }

    @Test(".structured recall — bodyless results, body tie-break keys — 1,040 drawers")
    func structuredRecallLatency() async throws {
        let (estate, storage) = try await makeLargeEstate()
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )

        let clock = ContinuousClock()
        let start = clock.now
        let (rows, reads) = try await storage.reads.measure {
            let stream = await estate.recall(frame, now: TestInstant.now)
            return await drain(stream)
        }
        let elapsed = clock.now - start
        let ms = Double(elapsed.components.seconds) * 1000.0
            + Double(elapsed.components.attoseconds) / 1e15

        print("[RecallLatencyBench] structured 1040-drawer: \(String(format: "%.1f", ms))ms, rows=\(rows.count)")

        // Result bounded by cap.
        #expect(rows.count <= Estate.recallCandidateCap,
            "structured recall must not exceed candidate cap")
        // The bounded structured scan returns rows without content.
        #expect(rows.allSatisfy { $0.content == "" },
            "structured recall must return content-stripped rows")
        // One cap-sized scan plus a body read for admitted ties; every admitted
        // row in this fixture shares the same event time.
        #expect(reads.rows <= 2 * Estate.recallCandidateCap,
            "structured recall must bound scan and tie-body reads by the candidate cap")
        #expect(reads.rows < Self.drawerCount)
        // A non-empty result whose rows were all counted: the read bound cannot pass on zero reads.
        #expect(!rows.isEmpty && reads.rows >= rows.count, "the counting row store sees the recall's drawers reads")
    }

    @Test(".full recall — with blob load — 1,040 drawers (baseline comparison)")
    func fullRecallLatency() async throws {
        let (estate, storage) = try await makeLargeEstate()
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )

        let clock = ContinuousClock()
        let start = clock.now
        let (rows, reads) = try await storage.reads.measure {
            let stream = await estate.recall(frame, now: TestInstant.now)
            return await drain(stream)
        }
        let elapsed = clock.now - start
        let ms = Double(elapsed.components.seconds) * 1000.0
            + Double(elapsed.components.attoseconds) / 1e15

        print("[RecallLatencyBench] full     1040-drawer: \(String(format: "%.1f", ms))ms, rows=\(rows.count)")

        #expect(rows.count <= Estate.recallCandidateCap)
        #expect(rows.allSatisfy { !$0.content.isEmpty },
            "full recall must return rows with content bodies")
        // Estate+liveRows.swift (the bounded scan and the `.full` re-fetch): one admissible cap-sized scan
        // plus at most one cap of candidate blobs, not a full-estate read.
        #expect(reads.rows <= 2 * Estate.recallCandidateCap,
            "full recall must bound scan and blob re-fetch by the candidate cap")
        #expect(reads.rows < Self.drawerCount)
        // A non-empty result whose rows were all counted: the read bound cannot pass on zero reads.
        #expect(!rows.isEmpty && reads.rows >= rows.count, "the counting row store sees the recall's drawers reads")
    }

    @Test(".structured recall limit=20 — bodyless paged results, body tie-break keys — 1,040 drawers")
    func structuredRecallLimitedLatency() async throws {
        let (estate, storage) = try await makeLargeEstate()
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            limit: 20,
            ordering: .byEventTimeDesc
        )

        let clock = ContinuousClock()
        let start = clock.now
        let (rows, reads) = try await storage.reads.measure {
            let stream = await estate.recall(frame, now: TestInstant.now)
            return await drain(stream)
        }
        let elapsed = clock.now - start
        let ms = Double(elapsed.components.seconds) * 1000.0
            + Double(elapsed.components.attoseconds) / 1e15

        print("[RecallLatencyBench] structured limit=20 1040-drawer: \(String(format: "%.1f", ms))ms, rows=\(rows.count)")

        // RecallStream pagination: limit=20 means pageSize=20; total rows ≤ cap.
        #expect(rows.count <= Estate.recallCandidateCap)
        // One cap-sized scan plus a body read for admitted ties; every admitted
        // row in this fixture shares the same event time.
        #expect(reads.rows <= 2 * Estate.recallCandidateCap)
        #expect(reads.rows < Self.drawerCount)
        // A non-empty result whose rows were all counted: the read bound cannot pass on zero reads.
        #expect(!rows.isEmpty && reads.rows >= rows.count, "the counting row store sees the recall's drawers reads")
    }
}
