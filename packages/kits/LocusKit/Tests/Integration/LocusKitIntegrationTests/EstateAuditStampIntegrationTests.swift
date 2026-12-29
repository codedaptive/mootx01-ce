import Foundation
import LocusKit
import Testing

@Suite(.scratchDirectory)
struct EstateAuditStampIntegrationTests {
    private let nowMillis: Int64 = 4_000_000_000_000
    private let now = Date(timeIntervalSince1970: 4_000_000_000)

    private func makeEstate() async throws -> Estate {
        try await Estate.create(
            storage: TestStorage.sqliteThrowing(TestStorage.tempURL()),
            owner: OwnerCredentials(ownerIdentifier: "audit-stamp-owner"),
            // The open seeds the clock; the draws at `nowMillis` expect logical
            // count 0, so the seed must be before `nowMillis`, not at it.
            now: TestInstant.now
        )
    }

    @Test func twoDrawsThroughEstateAtTheSameMillisecondAreDistinctAndOrdered() async throws {
        let estate = try await makeEstate()
        let first = try await estate.drawAuditStamp(nowMillis: nowMillis)
        let second = try await estate.drawAuditStamp(nowMillis: nowMillis)

        #expect(first.physicalTime == 4_000_000_000_000)
        #expect(second.physicalTime == 4_000_000_000_000)
        #expect(first.logicalCount == 0)
        #expect(second.logicalCount == 1)
        #expect(second.nodeID == first.nodeID)
        #expect(first < second)
    }

    @Test func estateDrawFollowsItsCaptureAuditStamp() async throws {
        let estate = try await makeEstate()
        let drawer = try await estate.capture(
            CaptureFrame(
                content: "audit stamp capture", channel: .typed, room: "audit-room",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
                embeddingModelID: "test-model", wing: "Audit Wing"
            ),
            now: now
        )
        let events = try await estate.auditTrail(rowID: drawer.id)
        try #require(events.count == 1)
        let written = try #require(events.first)
        #expect(written.verb == "capture")
        let drawn = try await estate.drawAuditStamp(nowMillis: nowMillis)

        #expect(written.hlc.physicalTime == 4_000_000_000_000)
        #expect(drawn.physicalTime == 4_000_000_000_000)
        #expect(drawn.nodeID == written.hlc.nodeID)
        #expect(drawn.logicalCount == written.hlc.logicalCount + 1)
        #expect(written.hlc < drawn)
    }
}
