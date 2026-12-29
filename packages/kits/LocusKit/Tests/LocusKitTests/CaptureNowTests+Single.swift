// CaptureNowTests+Single.swift

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

extension CaptureNowTests {
    // MARK: - Single drawer

    @Test("a single capture stamps the drawer and its nodes from the caller's now")
    func capture_uses_caller_now() async throws {
        let estate = try await sqliteEstate()
        let drawer = try await estate.capture(captureFrame("single drawer", subject: "single subject"), now: captureNowCaller)
        let stored = try await storedDrawer(estate, drawer.id)
        #expect(stored.filedAt == captureNowCaller)
        #expect(stored.eventTime == captureNowCaller, "event time defaults to the capture instant")
        #expect(stored.subjectAt == captureNowCaller)
        let stamps = try await nodeCreatedAt(estate, wing: "CaptureNow Wing", room: "capture-now-room")
        #expect(stamps.wing == captureNowCaller, "a wing created by this capture is stamped at the caller's now")
        #expect(stamps.room == captureNowCaller, "a room created by this capture is stamped at the caller's now")
    }

    @Test("a frame's own eventTime is kept while filedAt is the caller's now")
    func capture_preserves_event_time() async throws {
        let estate = try await sqliteEstate()
        let drawer = try await estate.capture(captureFrame("authored drawer", eventTime: captureNowAuthored), now: captureNowCaller)
        let stored = try await storedDrawer(estate, drawer.id)
        #expect(stored.eventTime == captureNowAuthored, "an explicit eventTime is kept")
        #expect(stored.filedAt == captureNowCaller, "filedAt is the caller's now even when eventTime is set")
    }

    @Test("the audit HLC of a single capture carries the caller's now")
    func capture_audit_uses_caller_now() async throws {
        let estate = try await inMemoryEstate()
        let drawer = try await estate.capture(captureFrame("audited drawer"), now: captureNowLater)
        let stored = try await storedDrawer(estate, drawer.id)
        #expect(stored.filedAt == captureNowLater)
        let audits = try await captureAudit(estate, drawer: stored)
        let physicalTimes = audits.map { $0.hlc.physicalTime }
        #expect(physicalTimes == [EpochMillis.from(captureNowLater)],
                "one capture audit event, physically stamped at the caller's now")
    }

    @Test("a single capture reports its event at the caller's now")
    func capture_telemetry_uses_caller_now() async throws {
        let estate = try await sqliteEstate()
        let estateTag = await estate.estateUUID.uuidString
        try await withIntellectusLock {
            let sink = EventSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            _ = try await estate.capture(captureFrame("telemetry drawer"), now: captureNowCaller)
            #expect(sink.captureTimes(forEstate: estateTag) == [captureNowCaller.timeIntervalSince1970])
            let metrics = sink.captureMetrics(forEstate: estateTag)
            #expect(metrics.map(\.name).sorted() == ["locuskit.drawer.capture_count", "locuskit.drawer.capture_latency_ms"])
            #expect(metrics.map(\.ts) == Array(repeating: captureNowCaller.timeIntervalSince1970, count: 2))
            #expect(metrics.first { $0.name == "locuskit.drawer.capture_latency_ms" }?.value ?? 0 > 0,
                    "capture latency measures elapsed work, not the supplied instant")
        }
    }

    @Test("a single capture's observer sessions observe and finish at the caller's now")
    func capture_observer_uses_caller_now() async throws {
        let log = InstantLog()
        let estate = try await observedSQLiteEstate(log)
        _ = try await estate.capture(captureFrame("observed drawer"), now: captureNowCaller)
        #expect(log.all == [captureNowCaller, captureNowCaller],
                "one observe for the insert and one finish, both at the caller's now")
    }

    // MARK: - Chest placement

    @Test("a drawer placed in a room's chest is stamped at the caller's now")
    func capture_in_chest_uses_caller_now() async throws {
        let estate = try await sqliteEstate()
        _ = try await estate.capture(captureFrame("chest seed", room: "chest-room", wing: "CaptureNow Chest"), now: captureNowCaller)
        try await estate.rebinRoom(wing: "CaptureNow Chest", room: "chest-room", now: captureNowCaller)
        let chest = try #require(try await estate.chests(in: "CaptureNow Chest", room: "chest-room").first)
        let drawer = try await estate.capture(captureFrame("chest drawer", room: "chest-room", wing: "CaptureNow Chest"), now: captureNowCaller)
        let stored = try await storedDrawer(estate, drawer.id)
        #expect(stored.parentNodeId == chest.chestNodeId, "the drawer is placed in the room's chest")
        #expect(stored.filedAt == captureNowCaller)
    }
}
