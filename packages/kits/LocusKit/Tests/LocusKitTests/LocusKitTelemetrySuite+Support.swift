// LocusKitTelemetrySuite+Support.swift
// The cleanup helper, store and estate builders, and sample noun builders the LocusKitTelemetrySuite tests share.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - Shared cleanup helper

    /// Restore global Intellectus state to (disabled, NoOpSink).
    /// Called from every test via defer so a throwing test still cleans up.
    static func resetIntellectus() {
        Intellectus.setEnabled(false)
        Intellectus.install(sink: NoOpSink.shared)
    }

    // MARK: - Store builder

    /// Build a fresh in-memory DrawerStore for each test.
    /// InMemory backend is used to keep tests fast and free from filesystem
    /// cleanup boilerplate. Each call produces an independent store with a
    /// fresh UUID so tests do not share state.
    static func makeInMemoryStore() async throws -> DrawerStore {
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        return try await DrawerStore(storage: storage, now: TestInstant.now)
    }

    /// Build a fresh SQLite-backed Estate for verb-layer event-emission tests.
    /// Uses a unique temp file per call so tests do not share state.
    static func makeEstate() async throws -> Estate {
        let url = TestStorage.tempURL()
        return try await Estate.create(
            storage: TestStorage.sqlite(url),
            owner: OwnerCredentials(ownerIdentifier: "tel-test-owner"),
            now: TestInstant.now
        )
    }

    /// Asserts that exactly one metric named `name` exists for `estateTag` and that its
    /// ts equals `expected` exactly. The verb takes `now` from its caller, so the emitted
    /// ts must equal that `now` in epoch seconds. 1_700_000_000.5 is exactly representable
    /// as a Double, so the comparison is exact.
    static func expectOneMetricWithTs(_ sink: CapturingSink, name: String, estateTag: String,
                                      ts expected: Double, verb: String) {
        let metrics = sink.metrics(named: name, forEstate: estateTag)
        #expect(metrics.count == 1,
                "\(verb) must emit exactly one \(name) metric for estate \(estateTag); got \(metrics.count)")
        guard let first = metrics.first, case let .metric(_, _, _, ts) = first else {
            Issue.record("\(verb): no .metric sample named \(name) for estate \(estateTag)")
            return
        }
        #expect(ts == expected,
                "\(verb): \(name) ts must be the caller's now in epoch seconds (\(expected)); got \(ts)")
    }

    // MARK: - Sample drawer / tunnel / fact builders

    static func sampleDrawer(id: String = "d1") -> Drawer {
        Drawer(
            id: TestStorage.tid(id),
            content: "telemetry test content \(id)",
            parentNodeId: "test-parent",
            addedBy: "newton",
            filedAt: Date(timeIntervalSince1970: 1_000_000),
            embeddingModelID: "test-model-v1",
            provenance: 0,
            adjectiveBitmap: 0,
            operationalBitmap: 0
        )
    }

    static func sampleTunnel(sourceId: String, targetId: String,
                             filedAt: Date = Date(timeIntervalSince1970: 1_000_001)) -> Tunnel {
        Tunnel(
            id: TestStorage.tid("tun-\(sourceId)-\(targetId)"),
            sourceWing: "wing-tel",
            sourceRoom: "room-tel",
            sourceDrawerId: TestStorage.tid(sourceId),
            targetWing: "wing-tel",
            targetRoom: "room-tel",
            targetDrawerId: TestStorage.tid(targetId),
            label: "relates_to",
            kind: .references,
            addedBy: "newton",
            filedAt: filedAt
        )
    }

    static func sampleKGFact(id: String = "f1", drawerID: String = "d1",
                             filedAt: Date = Date(timeIntervalSince1970: 1_000_002)) -> KGFact {
        KGFact(
            id: TestStorage.tid(id),
            subject: "SubjectA",
            predicate: "relatesTo",
            object: "ObjectB",
            sourceDrawerID: TestStorage.tid(drawerID),
            adjectiveBitmap: 0,
            operationalBitmap: 0,
            provenanceBitmap: 0,
            filedAt: filedAt
        )
    }

    /// A valid capture frame for batch tests. `content` is caller-supplied so each
    /// frame in a batch is distinct. `captureDate` is the optional import clock.
    static func sampleCaptureFrame(_ content: String, captureDate: Date? = nil) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "tel-batch-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "tel-test",
            embeddingModelID: "test-model-v1",
            captureDate: captureDate
        )
    }
}
