// EpochMillisRoundTripTests.swift
//
// The persisted millisecond paths of a drawer, on a SQLite estate:
// - a gated verb stamped at a sub-millisecond `now` writes an audit HLC whose
//   physical time is `now` rounded to the nearest millisecond. Truncation
//   would write the millisecond below.
// - a fractional `eventTime` (from the shared fixture
//   libs/SubstrateTypes/Tests/Conformance/epoch_millis_rounding.json, an
//   instant whose Date sits below its millisecond) is stored and read back to
//   the exact millisecond. The TEXT writer already rounds, so this half
//   confirms the stored value narrows to the caller's millisecond.

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("Drawer millisecond round trip", .scratchDirectory)
struct EpochMillisRoundTripTests {

    private func makeEstate() async throws -> Estate {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-epoch-millis-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return try await Estate.create(storage: TestStorage.sqlite(dir.appendingPathComponent("estate.sqlite3")),
                                       owner: OwnerCredentials(ownerIdentifier: "test-owner"),
                                       now: TestInstant.now)
    }

    @Test("a fractional eventTime reads back to its millisecond; a sub-ms now stamps the rounded millisecond")
    func drawerRoundTrip() async throws {
        let estate = try await makeEstate()
        // Fixture case "1970-2000, Swift Date path truncates low": the Date for
        // 1973-02-18T10:13:56.106Z truncates to ...105.
        let eventMillis: Int64 = 98_878_436_106
        let eventTime = Date(timeIntervalSince1970: Double(eventMillis) / 1000)
        #expect(Int64(eventTime.timeIntervalSince1970 * 1000) != eventMillis, "fixture instant must discriminate")
        let drawer = try await estate.capture(CaptureFrame(
            content: "epoch millis round trip", channel: .typed, room: "room-a",
            latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
            embeddingModelID: "minilm-v6", eventTime: eventTime), now: Date(timeIntervalSince1970: 1_700_000_000))

        let stored = try #require(try await estate.store.getDrawer(id: drawer.id))
        #expect(EpochMillis.from(stored.eventTime) == eventMillis)

        // 2096 + 0.7 ms: later than the capture seed and opening clock, so the
        // HLC takes this physical time; rounding gives ...001, truncation ...000.
        let now = Date(timeIntervalSince1970: 4_000_000_000.0007)
        try await estate.store.reanchorGated(drawerId: drawer.id, toRoom: "room-b",
                                             changedBy: "test", reason: "millis", now: now)
        let events = try await estate.auditTrail(rowID: drawer.id)
        #expect(events.last?.hlc.physicalTime == 4_000_000_000_001)
    }
}
