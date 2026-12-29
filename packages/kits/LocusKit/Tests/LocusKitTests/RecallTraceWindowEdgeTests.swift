import Testing
import Foundation
@testable import LocusKit

/// A row recalled at a window's edge second falls inside the window, on both
/// bounds, on SQLite: `recalledAt` and every bound are written as the
/// millisecond text (`ISO8601.string(from:)`), so the TEXT comparison agrees
/// with the instant comparison (LOCUSKIT_SPEC I-7).
@Suite("Recall trace window edges", .scratchDirectory)
struct RecallTraceWindowEdgeTests {

    private func makeSQLiteEstate() async throws -> Estate {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-recall-edge-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return try await Estate.create(
            storage: TestStorage.sqlite(dir.appendingPathComponent("estate.sqlite3")),
            owner: OwnerCredentials(ownerIdentifier: "edge-owner"),
            now: Date()
        )
    }

    @Test("a trace at the edge second is inside [since, now] at both bounds, for mark and prune too")
    func edgeSecondFallsInside() async throws {
        let estate = try await makeSQLiteEstate()
        // 2026-10-05T17:22:00.000Z, and the same second at .500.
        let edge = Date(timeIntervalSince1970: 1_791_220_920)
        let half = edge.addingTimeInterval(0.5)
        try await estate.insertRecallTraces([
            RecallTraceItem(id: "t-edge", target: "drawer-A", recalledAt: edge),
            RecallTraceItem(id: "t-half", target: "drawer-B", recalledAt: half),
        ], now: edge)

        let lower = try await estate.recentRecallTraces(since: edge, now: edge.addingTimeInterval(60))
        #expect(Set(lower.map(\.id)) == ["t-edge", "t-half"])
        let upper = try await estate.recentRecallTraces(since: edge.addingTimeInterval(-60), now: edge)
        #expect(upper.map(\.id) == ["t-edge"])
        #expect(upper.first?.recalledAt == edge)
        #expect(try await estate.markRecallTracesUsed(target: "drawer-A", since: edge, now: edge) == 1)
        #expect(try await estate.pruneRecallTraces(olderThan: edge) == 0)
        #expect(try await estate.pruneRecallTraces(olderThan: half.addingTimeInterval(0.001)) == 2)
    }
}
