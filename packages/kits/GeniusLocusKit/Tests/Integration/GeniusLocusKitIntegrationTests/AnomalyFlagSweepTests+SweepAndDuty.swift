// AnomalyFlagSweepTests+SweepAndDuty.swift
// AnomalyFlagSweepTests: the whole-estate sweep and the incremental anomaly duty (suite declared in AnomalyFlagSweepTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import GeniusLocusKit

extension AnomalyFlagSweepTests {
    @Test
    func anomalySweepScoreErrorLeavesScoredContainersOwed() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        for room in ["failure-alpha", "failure-beta"] {
            _ = try await kit.capture(handle, CaptureFrame(content: Self.cohortContents[0], channel: .typed,
                room: room, latticeAnchor: .udc("000"), addedBy: "anomaly-sweep-tests",
                embeddingModelID: Self.modelID), now: Self.captureNow)
        }
        let owed = try #require(await kit.anomalySweepOwedContainers(handle, now: now))
        try #require(owed.count >= 2)
        let checkpoints = try await kit.factCheckpoints(handle)
        let id = GeniusLocusKit.anomalySweepRosterID(containerNodeId: owed[1].nodeId)
        let prior = try await checkpoints.read(id: id, stream: GeniusLocusKit.anomalySweepStream)
        try #require(try await checkpoints.compareAndSwap(id: id, stream: GeniusLocusKit.anomalySweepStream,
            expected: prior, payload: Data("invalid-json".utf8), stamp: HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)))
        await #expect(throws: DecodingError.self) {
            try await kit.runAnomalySweepBatch(handle, limit: 2, now: now)
        }
        #expect(try await checkpoints.read(id: id, stream: GeniusLocusKit.anomalySweepStream) == Data("invalid-json".utf8))
        #expect(try await kit.readRoster(checkpoints, containerNodeId: owed[0].nodeId).1?.dirty == false)
        let retained = try #require(await kit.anomalySweepOwedByHandle[handle]?.containers)
        #expect(retained.contains(owed[0]))
        try await kit.close(handle)
    }

    // MARK: - Test 1: Sweep flags the outlier

    @Test("anomalyFlagSweep flags the cohesion outlier and leaves cohort members clear")
    func anomalyFlagSweepFlagsOutlier() async throws {
        let (kit, handle) = try await openEstate()
        let t0 = Date(timeIntervalSince1970: 1_750_000_000)

        // Plant 5 cohort items and 1 outlier in the same room.
        var cohortIDs: [String] = []
        for content in Self.cohortContents {
            let d = try await captureInRoom(content: content, kit: kit, handle: handle)
            cohortIDs.append(d.id)
        }
        let outlierDrawer = try await captureInRoom(
            content: Self.outlierContent, kit: kit, handle: handle)

        // Run the sweep with the default threshold (2.0).
        let changed = try await kit.anomalyFlagSweep(handle: handle, now: t0)

        // Exactly 1 drawer should change state (the outlier gains bit 26).
        #expect(changed == 1, "exactly one drawer transitions to isAnomalous = true")

        // Verify the bit directly from the database via drawersIn.
        let estate = try await kit.estate(for: handle)
        let drawers = try await estate.drawersIn(
            wing: Self.wing, room: Self.room)

        let byID = Dictionary(uniqueKeysWithValues: drawers.map { ($0.id, $0) })

        // Outlier must be flagged.
        let outlierRow = try #require(byID[outlierDrawer.id], "outlier drawer must be in the room")
        #expect(outlierRow.isAnomalous, "outlier must have bit 26 set after sweep")

        // All cohort drawers must remain clear.
        for id in cohortIDs {
            if let row = byID[id] {
                #expect(!row.isAnomalous, "cohort drawer \(id) must not have bit 26 set")
            }
        }
    }

    // MARK: - Test 1b: The incremental duty scores only touched rooms

    @Test("anomaly duty owes a room until scored, then only after a write touches it again")
    func anomalyDutyScoresOnlyTouchedRooms() async throws {
        let (kit, handle) = try await openEstate()
        let t0 = Date(timeIntervalSince1970: 1_750_000_000)
        for content in Self.cohortContents {
            _ = try await captureInRoom(content: content, kit: kit, handle: handle)
        }
        let outlier = try await captureInRoom(content: Self.outlierContent, kit: kit, handle: handle)

        // Never scored: the room is owed.
        let owedBefore = try #require(await kit.anomalySweepOwedContainers(handle, now: t0))
        #expect(owedBefore.contains { $0.wing == Self.wing && $0.room == Self.room })
        #expect(try await kit.dutyDebt(.anomalySweep, in: handle, now: t0) == owedBefore.count)

        // One batch wide enough for every owed room scores them all and flags the outlier.
        let scored = try await kit.runAnomalySweepBatch(handle, limit: owedBefore.count, now: t0)
        #expect(scored == owedBefore.count)
        let estate = try await kit.estate(for: handle)
        let flagged = try await estate.drawersIn(wing: Self.wing, room: Self.room).filter(\.isAnomalous).map(\.id)
        #expect(flagged == [outlier.id])

        // Scored and untouched: nothing owed, so the resident's tick costs no scoring.
        #expect(try await kit.dutyDebt(.anomalySweep, in: handle, now: t0) == 0)

        // A write into the room after the scoring makes exactly that room owed again.
        _ = try await captureInRoom(content: Self.cohortContents[0], kit: kit, handle: handle,
                                    now: t0.addingTimeInterval(0.5))
        let owedAfter = try #require(await kit.anomalySweepOwedContainers(handle, now: t0.addingTimeInterval(1)))
        #expect(owedAfter.count == 1)
        #expect(owedAfter.first?.room == Self.room)
    }

    @Test("a fresh estate's sweep converges in about owed / batch batches, listing each room once")
    func freshEstateSweepConvergesWithoutRelisting() async throws {
        let (kit, handle) = try await openEstate()
        // One room beyond the shipping batch forces a second batch, without
        // seeding rooms that add no new cursor or convergence boundary.
        let rooms = await kit.dutyLimits(for: handle).anomalySweepChests + 1
        for room in 0..<rooms {
            for (i, content) in (Self.cohortContents + [Self.outlierContent]).enumerated() {
                _ = try await kit.capture(handle, CaptureFrame(content: content, channel: .typed, room: "cohort-\(room)",
                    latticeAnchor: .udc("000"), addedBy: "anomaly-sweep-tests", embeddingModelID: Self.modelID), now: Self.captureNow.addingTimeInterval(TimeInterval(room * (Self.cohortContents.count + 1) + i)))
            }
        }
        let now = Date()
        let owed = try #require(await kit.anomalySweepOwedContainers(handle, now: now)).count
        #expect(owed >= rooms, "every never-scored room is owed: \(owed)")
        // The cursor starts at the head, the instant before the first read,
        // not at the last capture the history fold would have walked to.
        let cursorData = try await kit.factCheckpoints(handle).read(
            id: GeniusLocusKit.anomalySweepCursorID, stream: GeniusLocusKit.anomalySweepStream)
        let cursor = try cursorData.map { try JSONDecoder().decode(GeniusLocusKit.AnomalySweepCursor.self, from: $0) }
        #expect(cursor?.physicalTime == Int64((now.timeIntervalSince1970 * 1000).rounded(.down)) - 1)
        let listed = await kit.anomalySweepRoomListings
        let roomCount = try await kit.estate(for: handle).roomLevelFingerprints().count
        #expect(listed == roomCount, "the first read lists each room once (the tree walk)")
        let batch = await kit.dutyLimits(for: handle).anomalySweepChests
        var batches = 0
        while true {
            _ = try await kit.enqueueDuty(.anomalySweep, in: handle, now: now)
            let report = try await kit.drainDuty(.anomalySweep, in: handle, now: now)
            batches += 1
            if report.remainingDebt == 0 || batches > owed { break }
        }
        #expect(batches <= (owed + batch - 1) / batch + 1, "\(batches) batches for \(owed) owed at \(batch) a batch")
        #expect(await kit.anomalySweepRoomListings == listed, "no batch re-listed a room")
        #expect(try await kit.dutyDebt(.anomalySweep, in: handle, now: now) == 0)

        func flags() async throws -> [String: Bool] {
            let drawers = try await kit.estate(for: handle).allDrawers()
            return Dictionary(uniqueKeysWithValues: drawers.map { ($0.id, $0.isAnomalous) })
        }
        let swept = try await flags()
        #expect(swept.values.filter { $0 }.count == rooms, "one outlier flagged per room")
        _ = try await kit.anomalyFlagSweep(handle: handle, now: now)
        #expect(try await flags() == swept, "the duty's flags are the whole-estate sweep's")
    }

    /// The whole-estate sweep writes every container's roster row clean and
    /// no audit cursor. A write after it is visible only in the audit history
    /// (the listing owes dirty and unscored containers, not clean ones), so
    /// the duty's first owed read folds that history instead of starting its
    /// cursor at the head: the room the write touched is owed, and the duty
    /// leaves the flags the whole-estate sweep would. Twin of Rust
    /// `a_write_after_a_whole_sweep_is_owed_by_the_duty`.
    @Test("a write after a whole-estate sweep is owed by the duty, and the duty's flags are the sweep's")
    func aWriteAfterAWholeSweepIsOwed() async throws {
        let (kit, handle) = try await openEstate()
        for content in Self.cohortContents {
            _ = try await captureInRoom(content: content, kit: kit, handle: handle)
        }
        _ = try await kit.anomalyFlagSweep(handle: handle, now: Date())
        let outlier = try await captureInRoom(content: Self.outlierContent, kit: kit, handle: handle)
        // The read comes after the capture: a cursor started at its head
        // would sit past the capture's audit event.
        let now = Date().addingTimeInterval(1)
        let owed = try #require(await kit.anomalySweepOwedContainers(handle, now: now))
        #expect(owed.contains { $0.room == Self.room }, "the room the capture touched is owed: \(owed)")
        while true {
            _ = try await kit.enqueueDuty(.anomalySweep, in: handle, now: now)
            let report = try await kit.drainDuty(.anomalySweep, in: handle, now: now)
            if report.remainingDebt == 0 || report.unitsPaid == 0 { break }
        }
        func flags() async throws -> [String: Bool] {
            let drawers = try await kit.estate(for: handle).allDrawers()
            return Dictionary(uniqueKeysWithValues: drawers.map { ($0.id, $0.isAnomalous) })
        }
        let swept = try await flags()
        #expect(swept[outlier.id] == true, "the duty flagged the outlier")
        _ = try await kit.anomalyFlagSweep(handle: handle, now: now)
        #expect(try await flags() == swept, "the duty's flags are the whole-estate sweep's")
    }

    // MARK: - Test 1c: The owed set is kept between batches

    @Test("anomaly duty keeps its owed set between batches: a partial batch leaves the remainder in order, a write puts a scored container back")
    func anomalyDutyKeepsOwedSetBetweenBatches() async throws {
        let (kit, handle) = try await openEstate()
        let t0 = Date(timeIntervalSince1970: 1_750_000_000)
        func capture(_ content: String, room: String, now: Date) async throws {
            _ = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: room, latticeAnchor: LatticeAnchor.udc("000"),
                addedBy: "anomaly-sweep-tests", embeddingModelID: Self.modelID), now: now)
        }
        // Three rooms seeded and every first scoring paid: nothing owed.
        for room in ["alpha", "beta", "gamma"] {
            for content in Self.cohortContents.prefix(3) { try await capture(content, room: room, now: t0) }
        }
        let first = try #require(await kit.anomalySweepOwedContainers(handle, now: t0))
        _ = try await kit.runAnomalySweepBatch(handle, limit: first.count, now: t0)
        #expect(try #require(await kit.anomalySweepOwedContainers(handle, now: t0)).isEmpty)

        // One write per room owes exactly the three containers.
        for room in ["alpha", "beta", "gamma"] { try await capture(Self.cohortContents[3], room: room, now: t0.addingTimeInterval(1)) }
        let owed = try #require(await kit.anomalySweepOwedContainers(handle, now: t0.addingTimeInterval(1)))
        #expect(Set(owed.map(\.room)) == ["alpha", "beta", "gamma"] && owed.count == 3)

        // A batch of one scores the first owed container; the remainder
        // stays owed, in order, without another listing.
        #expect(try await kit.runAnomalySweepBatch(handle, limit: 1, now: t0.addingTimeInterval(1)) == 1)
        let remaining = try #require(await kit.anomalySweepOwedContainers(handle, now: t0.addingTimeInterval(1)))
        #expect(remaining == Array(owed.dropFirst()))
        #expect(try await kit.dutyDebt(.anomalySweep, in: handle, now: t0.addingTimeInterval(1)) == 2)

        // Two writes into the scored container put it back, once, at the end.
        let scored = owed[0]
        try await capture(Self.cohortContents[4], room: scored.room, now: t0.addingTimeInterval(1.25))
        try await capture(Self.outlierContent, room: scored.room, now: t0.addingTimeInterval(1.5))
        #expect(try #require(await kit.anomalySweepOwedContainers(handle, now: t0.addingTimeInterval(2))) == Array(owed.dropFirst()) + [scored])

        // Paying everything empties the set.
        #expect(try await kit.runAnomalySweepBatch(handle, limit: 8, now: t0.addingTimeInterval(2)) == 3)
        #expect(try #require(await kit.anomalySweepOwedContainers(handle, now: t0.addingTimeInterval(3))).isEmpty)
    }
}
