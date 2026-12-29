// CaptureNowTests.swift
//
// Caller clocks: capture clocks (drawer clocks, node creation, coverage,
// telemetry and source-mutation observation) and the instant the five verbs
// (reanchor, recall, withdraw, mutate, captureDatasetHandle) stamp
// (CaptureNowTests+Verbs.swift). CaptureNowTests+Forwarding.swift covers the
// store writes that forward the caller's instant to the source-mutation
// observer. A batch frame's captureDate overrides its row clocks and audit
// seed, not the call clock. Audit HLCs remain monotonic even when a supplied
// seed is historical. The capture test names are the Rust twins (R-14). The verb
// tests (+Verbs) have Rust proofs under other names: rust/src/estate_verbs/tests/verb_now.rs
// for reanchor, mutate, withdraw and captureDatasetHandle, and recall_traces.rs
// `prune_deletes_old_keeps_new` for recall.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

/// The caller's instant, 2001-01-01T00:00:00Z, far from the wall clock.
let captureNowCaller = Date(timeIntervalSince1970: 978_307_200)
/// An instant after the wall clock, 2100-01-01T00:00:00Z, used by the single
/// audit and batch capture-date tests for row clocks and audit physical time.
/// `DrawerStore` seeds its HLC from the `now` it opens at (`TestInstant.now`); the HLC
/// never moves backwards, so a historical seed cannot force its physical time
/// below that opening value. SQLite packs an HLC to 40 physical bits, so
/// these tests use InMemory, which keeps the HLC whole.
let captureNowLater = Date(timeIntervalSince1970: 4_102_444_800)
/// A per-row capture date from before the caller's instant.
let captureNowAuthored = Date(timeIntervalSince1970: 946_684_800)

@Suite("CaptureNowTests", .serialized, .scratchDirectory)
struct CaptureNowTests {

    // MARK: - Fixtures

    func sqliteEstate() async throws -> Estate {
        try await Estate.create(storage: TestStorage.sqlite(TestStorage.tempURL()),
                                owner: OwnerCredentials(ownerIdentifier: "capture-now-owner"),
                                now: TestInstant.now)
    }

    func inMemoryEstate() async throws -> Estate {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        return try await Estate.create(storage: storage,
                                       owner: OwnerCredentials(ownerIdentifier: "capture-now-owner"),
                                       now: TestInstant.now)
    }

    func captureFrame(_ content: String, room: String = "capture-now-room",
                              wing: String = "CaptureNow Wing", eventTime: Date? = nil,
                              subject: String? = nil, captureDate: Date? = nil) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: room,
                     latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "capture-now",
                     embeddingModelID: "minilm-v6", eventTime: eventTime, wing: wing,
                     subject: subject, captureDate: captureDate)
    }

    func storedDrawer(_ estate: Estate, _ id: String) async throws -> Drawer {
        let drawers = try await estate.allDrawers()
        return try #require(drawers.first(where: { $0.id == id }))
    }

    /// The wing and room node `createdAt` stamps for one wing/room pair.
    func nodeCreatedAt(_ estate: Estate, wing: String, room: String) async throws -> (wing: Date, room: Date) {
        let root = try #require(try await estate.nodeStore.rootNode())
        let wingNode = try #require(try await estate.nodeStore.findNode(displayName: wing, parentId: root.id))
        let roomNode = try #require(try await estate.nodeStore.findNode(displayName: room, parentId: wingNode.id))
        return (wingNode.createdAt, roomNode.createdAt)
    }

    /// The capture audit events of one drawer.
    func captureAudit(_ estate: Estate, drawer: Drawer) async throws -> [AuditEvent] {
        let rowID = try #require(UUID(uuidString: drawer.id))
        return try await estate.auditEventsForRow(rowID).filter { $0.verb == "capture" }
    }

    // MARK: - Source-mutation observer

    /// Every `now` the observer's sessions were handed, in call order.
    final class InstantLog: @unchecked Sendable {
        private let lock = NSLock()
        private var instants: [Date] = []
        func record(_ instant: Date) { lock.withLock { instants.append(instant) } }
        var all: [Date] { lock.withLock { instants } }
    }

    private struct ClockSession: DrawerSourceMutationSession {
        let log: InstantLog
        func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws {
            log.record(now)
        }
        func finish(rows: any RowStore, now: Date) async throws {
            log.record(now)
        }
    }

    private struct ClockObserver: DrawerSourceMutationObserver {
        let log: InstantLog
        func makeSession() -> any DrawerSourceMutationSession { ClockSession(log: log) }
    }

    func observedSQLiteEstate(_ log: InstantLog) async throws -> Estate {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await Estate.create(storage: storage,
                                             owner: OwnerCredentials(ownerIdentifier: "capture-now-owner"),
                                             now: TestInstant.now)
        let installed = await estate.installSourceMutationObserver(backing: storage,
                                                                   observer: ClockObserver(log: log))
        #expect(installed)
        return estate
    }

    // MARK: - Capture events

    /// Collects capture events and metrics for the estate under test.
    final class EventSink: StatsSink, @unchecked Sendable {
        private let lock = NSLock()
        private var samples: [StatSample] = []
        func receive(_ sample: StatSample) { lock.withLock { samples.append(sample) } }
        /// The timestamps of the capture events one estate emitted, in order.
        func captureTimes(forEstate tag: String) -> [Double] {
            lock.withLock {
                samples.compactMap { sample -> Double? in
                    guard case let .event(kind, _, _, estate, ts) = sample,
                          kind == .capture, estate == tag else { return nil }
                    return ts
                }
            }
        }
        /// Capture metrics emitted by one estate, with their timestamps and values.
        func captureMetrics(forEstate tag: String) -> [(name: String, ts: Double, value: Double)] {
            lock.withLock {
                samples.compactMap { sample in
                    guard case let .metric(name, value, tags, ts) = sample,
                          tags["estate"] == tag,
                          name == "locuskit.drawer.capture_latency_ms"
                            || name == "locuskit.drawer.capture_count" else { return nil }
                    return (name, ts, value)
                }
            }
        }
    }
}
