import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension EvaluatorTests {

    // MARK: - Structured-tier filters (§ 7.9.4 step 3)

    @Test(".inRoom returns only matching room")
    func inRoom_filtersByRoom() async throws {
        let estate = try await makeEstate()
        _ = try await captureAndConfirm(frame(content: "a1", room: "room-a"), into: estate)
        _ = try await captureAndConfirm(frame(content: "a2", room: "room-a"), into: estate)
        _ = try await captureAndConfirm(frame(content: "b1", room: "room-b"), into: estate)
        let stream = await estate.recall(
            RecallFrame(filterChain: [.inRoom("room-a")]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 2)
        // The room filter is applied in the predicate. Under the node-tree model
        // Drawer has no room field, so the result struct cannot show the room.
    }

    @Test(".createdAfter returns only drawers filed strictly after the timestamp")
    func createdAfter_filtersByTime() async throws {
        let estate = try await makeEstate()
        let d1 = try await captureAndConfirm(frame(content: "first"), into: estate)
        let mid = d1.filedAt.addingTimeInterval(1)
        let d2 = try await captureAndConfirm(frame(content: "second"), into: estate, now: mid.addingTimeInterval(1))
        let stream = await estate.recall(
            RecallFrame(filterChain: [.createdAfter(mid)]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 1)
        #expect(rows.first?.id == d2.id)
        #expect(rows.first?.id != d1.id)
    }

    @Test(".eventAfter/.eventBefore window on eventTime, inclusive at the edges")
    func eventWindow_filtersByEventTime() async throws {
        let estate = try await makeEstate()
        let iso = ISO8601DateFormatter()
        let early = iso.date(from: "2023-05-08T13:00:00Z")!
        let edge = iso.date(from: "2023-07-17T14:31:00Z")!
        let late = iso.date(from: "2023-11-30T09:00:00Z")!
        var f1 = frame(content: "early"); f1.eventTime = early
        var f2 = frame(content: "edge"); f2.eventTime = edge
        var f3 = frame(content: "late"); f3.eventTime = late
        _ = try await captureAndConfirm(f1, into: estate)
        let d2 = try await captureAndConfirm(f2, into: estate)
        _ = try await captureAndConfirm(f3, into: estate)
        // [June 1, edge] — the edge drawer sits exactly on the upper bound
        // and must be INSIDE (inclusive window semantics, unlike created*).
        let stream = await estate.recall(RecallFrame(filterChain: [
            .all([.eventAfter(iso.date(from: "2023-06-01T00:00:00Z")!),
                  .eventBefore(edge)])
        ]), now: TestInstant.now)
        let rows = await drain(stream)
        #expect(rows.count == 1)
        #expect(rows.first?.id == d2.id)
    }

    @Test(".createdBefore returns only drawers filed strictly before the timestamp")
    func createdBefore_filtersByTime() async throws {
        let estate = try await makeEstate()
        let d1 = try await captureAndConfirm(frame(content: "first"), into: estate)
        let mid = d1.filedAt.addingTimeInterval(1)
        _ = try await captureAndConfirm(frame(content: "second"), into: estate, now: mid.addingTimeInterval(1))
        let stream = await estate.recall(
            RecallFrame(filterChain: [.createdBefore(mid)]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 1)
        #expect(rows.first?.id == d1.id)
    }
}
