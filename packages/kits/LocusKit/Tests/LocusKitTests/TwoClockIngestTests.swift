// TwoClockIngestTests.swift
//
// Verifies the two-clock separation: `filedAt` is the ingest instant
// (when the row entered the store, the CRDT/audit anchor), `eventTime`
// is when the thing happened or was authored in the world. For streaming
// capture the two coincide; for bulk historical ingestion the caller
// supplies `eventTime` explicitly.
//
// The tests cover CaptureFrame threading, persistence round-trip,
// fingerprint correctness — captureWeekBucket keys off eventTime not filedAt —
// and the schema refusing a row with no event time. The column is NOT NULL
// since schema v23; the v23 hop repaired every older row with its creation time, and no reader
// substitutes anything.

import Testing
import SubstrateTypes
import Foundation
import PersistenceKit
@testable import LocusKit

@Suite("Two-clock ingest — event time vs ingest time (ING-01)", .scratchDirectory)
struct TwoClockIngestTests {

    // The Unix epoch: an authorship date far before any ingest instant,
    // so the two clocks are visibly apart.
    private let historical = Date(timeIntervalSince1970: 0)
    private let captureNow = Date(timeIntervalSince1970: 1_700_000_000)

    /// Build a fresh estate on a unique temp path (mirrors
    /// EstateVerbTests.makeEstate).
    private func makeEstate() async throws -> Estate {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-ing01-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        return try await Estate.create(storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"), now: captureNow)
    }

    private func frame(eventTime: Date? = nil) -> CaptureFrame {
        CaptureFrame(
            content: "imported message",
            channel: .importedFile,
            room: "inbox",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "importer",
            embeddingModelID: "minilm-v6",
            eventTime: eventTime
        )
    }

    // MARK: - CaptureFrame threading

    @Test("explicit eventTime is preserved; filedAt is the capture instant")
    func explicitEventTime() async throws {
        let estate = try await makeEstate()
        let drawer = try await estate.capture(frame(eventTime: historical), now: captureNow)
        #expect(drawer.eventTime == historical)
        // filedAt is "now", distinct from the historical authorship date.
        #expect(drawer.filedAt == captureNow)
        #expect(drawer.filedAt.timeIntervalSince(historical) > 1_000_000)
    }

    @Test("nil eventTime defaults to the capture instant (= filedAt)")
    func nilEventTimeDefaultsToFiledAt() async throws {
        let estate = try await makeEstate()
        let drawer = try await estate.capture(frame(eventTime: nil), now: captureNow)
        #expect(drawer.eventTime == captureNow)
        #expect(drawer.filedAt == captureNow)
    }

    // MARK: - Persistence round-trip

    @Test("both clocks are distinct and correct after round-trip")
    func bothClocksDistinctAfterRoundTrip() async throws {
        let (store, url) = try await TestStorage.makeStore()
        let filed = Date()
        let d = Drawer(content: "c", parentNodeId: "test-parent", addedBy: "a",
                       filedAt: filed, eventTime: historical, embeddingModelID: "m")
        try await store.addDrawer(d, now: filed)
        let back = try #require(try await store.getDrawer(id: d.id))
        #expect(back.eventTime == historical)
        // filedAt survives as the recent ingest instant, not collapsed
        // onto eventTime.
        #expect(abs(back.filedAt.timeIntervalSince(filed)) < 1.0)
        #expect(back.filedAt != back.eventTime)
    }

    // MARK: - Fingerprint keys off eventTime

    private func fpDrawer(filedAt: Date, eventTime: Date) -> Drawer {
        // Identical content / bitmaps / lineage / lattice across calls;
        // only the two clocks vary per test.
        Drawer(content: "same", parentNodeId: "test-parent", addedBy: "a",
               filedAt: filedAt, eventTime: eventTime, embeddingModelID: "m",
               lineageID: UUID(uuidString: "AAAAAAAA-0000-0000-0000-000000000001")!,
               udcCode: "613.71", wikidataQID: "Q42")
    }

    @Test("different eventTime, identical content → different fingerprints")
    func differentEventTimeDifferentFingerprint() {
        let fam = EstateFingerprintFamilies(estateUUID: "3C4D5E6F-1111-4111-A111-11111111111C")
        let filed = Date(timeIntervalSince1970: 1_700_000_000)
        // Two event times in different capture-week buckets.
        let a = fpDrawer(filedAt: filed, eventTime: Date(timeIntervalSince1970: 1_580_000_000)) // 2020
        let b = fpDrawer(filedAt: filed, eventTime: Date(timeIntervalSince1970: 1_700_000_000)) // 2023
        #expect(fam.fingerprint(of: a) != fam.fingerprint(of: b))
    }

    @Test("same eventTime, different filedAt → identical fingerprints")
    func sameEventTimeIdenticalFingerprint() {
        let fam = EstateFingerprintFamilies(estateUUID: "3C4D5E6F-1111-4111-A111-11111111111C")
        let event = Date(timeIntervalSince1970: 1_600_000_000)
        // filedAt differs by years; the fingerprint must not move.
        let a = fpDrawer(filedAt: Date(timeIntervalSince1970: 1_600_000_000), eventTime: event)
        let b = fpDrawer(filedAt: Date(timeIntervalSince1970: 1_750_000_000), eventTime: event)
        #expect(fam.fingerprint(of: a) == fam.fingerprint(of: b))
    }

    // MARK: - The schema refuses a row with no event time

    @Test("a raw drawers row that omits eventTime is refused by the schema (NOT NULL since v23)")
    func rowWithoutEventTimeIsRefused() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        _ = try await DrawerStore(storage: storage, now: captureNow)
        await #expect(throws: (any Error).self) {
            _ = try await storage.rowStore.insert(
                table: "drawers",
                values: [
                    "id": .text("no-event-time"),
                    "content": .text("legacy content"),
                    "parent_node_id": .text("test-parent"),
                    "addedBy": .text("a"),
                    "filedAt": .timestamp(Date()),
                    "embeddingModelID": .text("m")
                    // eventTime omitted on purpose: the constraint refuses the row
                ]
            )
        }
    }
}
