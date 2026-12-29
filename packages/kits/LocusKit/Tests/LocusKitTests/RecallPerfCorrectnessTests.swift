import Testing
import Foundation
@testable import LocusKit

/// Correctness checks for the locus-lane recall path:
///
///   1. **Bounded trace (nil limit)** — a recall over an N-drawer estate with no
///      explicit limit writes at most `recallCandidateCap` (256) recall_trace rows.
///
///   2A. **No-blob scan for .structured callers** — without a content predicate,
///       `.structured` emits the projected rows with `content = ""`. The evaluator
///       may read tied bodies separately as ordering keys.
///
///   2B. **Full re-fetch for .full callers** — without a content predicate, a
///       `.full` recall re-fetches all live candidates after the no-blob scan,
///       so the caller receives their content bodies.
///
///   2C. **Opt-in trace** — recall-trace rows are written only when
///       `frame.traceLimit` is set. `frame.limit` sets the stream page size
///       and influences the scan bound; `traceLimit` is a separate opt-in field.
///
///   3. **Bounded candidate scan keeps the newest rows** — for the test's
///      admissible >256-drawer SQLite estate, recall returns the newest 256
///      drawers in (eventTime DESC, content DESC, id DESC) order.
///
/// All tests use a SQLite-backed estate to exercise the real storage layer.
/// InMemory would be valid for logic but cannot prove the SQL no-blob projection.
@Suite("RecallPerfCorrectnessTests — bounded trace, no-blob, and cap correctness", .scratchDirectory)
struct RecallPerfCorrectnessTests {

    // MARK: - Helpers

    func makeSQLiteEstate(owner: String = "perf-owner") async throws -> (Estate, URL) {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-recall-perf-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        let estate = try await Estate.create(
            storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: owner),
            now: Date()
        )
        return (estate, path)
    }

    /// Capture `count` drawers, returning their IDs in insertion (filedAt) order.
    func captureN(_ count: Int, into estate: Estate, room: String = "r") async throws -> [String] {
        var ids: [String] = []
        for i in 0..<count {
            let frame = CaptureFrame(
                content: "content-\(i)",
                channel: .typed,
                room: room,
                latticeAnchor: LatticeAnchor(udcCode: "004"),
                addedBy: "agent",
                embeddingModelID: "minilm-v6"
            )
            let d = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000 + Double(i)))
            ids.append(d.id)
        }
        return ids
    }

    /// Capture drawers in one batch with per-frame instants, returning IDs in input order.
    func captureBatchN(
        _ count: Int, into estate: Estate, room: String = "r"
    ) async throws -> [String] {
        let frames = (0..<count).map { i in
            let instant = Date(timeIntervalSince1970: 1_700_000_000 + Double(i))
            return CaptureFrame(
                content: "content-\(i)",
                channel: .typed,
                room: room,
                latticeAnchor: LatticeAnchor(udcCode: "004"),
                addedBy: "agent",
                embeddingModelID: "minilm-v6",
                eventTime: instant,
                captureDate: instant
            )
        }
        // Per-frame event clocks preserve newest-first ordering; the batch clock
        // is the last frame's instant so setup needs only one capture transaction.
        return try await estate.captureBatch(
            frames, now: Date(timeIntervalSince1970: 1_700_000_000 + Double(count - 1))
        ).map(\.id)
    }
}
