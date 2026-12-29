// CaptureNowTests+Batch.swift

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

extension CaptureNowTests {
    /// The `updatedAt` stamp of the coverage row for one wing/room pair.
    private func containerUpdatedAt(_ estate: Estate, wing: String, room: String) async throws -> Date {
        let rows = try await estate.store.storage.rowStore.query(table: "container_fingerprints",
            where: .and([
                .eq(Column(table: "container_fingerprints", name: "wing"), .text(wing)),
                .eq(Column(table: "container_fingerprints", name: "room"), .text(room)),
            ]),
            orderBy: [], limit: nil, offset: nil)
        guard case .timestamp(let stamp)? = rows.first?["updatedAt"] else {
            Issue.record("no container row for \(wing)/\(room)")
            return .distantPast
        }
        return stamp
    }

    // MARK: - Batch

    @Test("a batch stamps every drawer, its nodes and its coverage row from the batch now")
    func capture_batch_uses_caller_now() async throws {
        let estate = try await sqliteEstate()
        let drawers = try await estate.captureBatch([
            captureFrame("batch one", room: "batch-room", wing: "CaptureNow Batch", subject: "batch one subject"),
            captureFrame("batch two", room: "batch-room", wing: "CaptureNow Batch", subject: "batch two subject"),
        ], now: captureNowCaller)
        for drawer in drawers {
            let stored = try await storedDrawer(estate, drawer.id)
            #expect(stored.filedAt == captureNowCaller)
            #expect(stored.eventTime == captureNowCaller)
            #expect(stored.subjectAt == captureNowCaller)
        }
        let stamps = try await nodeCreatedAt(estate, wing: "CaptureNow Batch", room: "batch-room")
        #expect(stamps.wing == captureNowCaller)
        #expect(stamps.room == captureNowCaller)
        let coverage = try await containerUpdatedAt(estate, wing: "CaptureNow Batch", room: "batch-room")
        #expect(coverage == captureNowCaller, "the coverage row is stamped at the batch now")
    }

    @Test("a batch keeps a frame's captureDate as its filedAt, event fallback and audit instant")
    func capture_batch_preserves_capture_date() async throws {
        // In memory so the audit HLC is exact; see captureNowLater.
        let estate = try await inMemoryEstate()
        let drawers = try await estate.captureBatch([
            captureFrame("dated", subject: "dated subject", captureDate: captureNowLater),
            captureFrame("undated", subject: "undated subject"),
        ], now: captureNowCaller)
        let dated = try await storedDrawer(estate, drawers[0].id)
        #expect(dated.filedAt == captureNowLater, "captureDate is the row's filedAt")
        #expect(dated.eventTime == captureNowLater, "event time falls back to captureDate")
        #expect(dated.subjectAt == captureNowLater, "subjectAt follows captureDate")
        let physicalTimes = try await captureAudit(estate, drawer: dated).map { $0.hlc.physicalTime }
        #expect(physicalTimes == [EpochMillis.from(captureNowLater)], "the audit HLC is seeded from captureDate")
        let undated = try await storedDrawer(estate, drawers[1].id)
        #expect(undated.filedAt == captureNowCaller, "a frame without captureDate takes the batch now")
        #expect(undated.eventTime == captureNowCaller)
    }

    @Test("a batch reports one event per drawer at the batch now")
    func capture_batch_telemetry_uses_caller_now() async throws {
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
            _ = try await estate.captureBatch([
                captureFrame("telemetry one"),
                captureFrame("telemetry two", captureDate: captureNowCaller.addingTimeInterval(60)),
            ], now: captureNowCaller)
            let instant = captureNowCaller.timeIntervalSince1970
            #expect(sink.captureTimes(forEstate: estateTag) == [instant, instant])
        }
    }

    @Test("a batch's observer sessions observe and finish at the batch now, whatever a row's captureDate")
    func capture_batch_observer_uses_caller_now() async throws {
        let log = InstantLog()
        let estate = try await observedSQLiteEstate(log)
        _ = try await estate.captureBatch([
            captureFrame("observed one"),
            captureFrame("observed two", captureDate: captureNowAuthored),
            captureFrame("observed three"),
        ], now: captureNowCaller)
        #expect(log.all == Array(repeating: captureNowCaller, count: 4),
                "three observes and one finish, all at the batch now")
    }
}
