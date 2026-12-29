// LocusKitTelemetrySuite+EventEmissionTests.swift
// The §7 verb-layer event emissions suite of LocusKitTelemetrySuite.
// Over 300 lines: a test moved to an extension of LocusKitTelemetrySuite.EventEmissionTests in
// another file would not see the suite-level helpers it calls without naming their type.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - §7 Verb-layer event emissions

    @Suite("§7 LocusKitTelemetry — verb-layer event emissions", .scratchDirectory)
    struct EventEmissionTests {
        private let now = Date(timeIntervalSince1970: 1_700_000_000.5)

        /// Drawer capture emits exactly one StatSample.event with kind=.capture,
        /// nounType=0 (drawer), matching rowID and estate UUID.
        @Test("capture(CaptureFrame) emits StatSample.event with kind=.capture")
        func capture_drawer_emits_capture_event() async throws {
            try await withIntellectusLock {
                let estate = try await makeEstate()
                let estateTag = await estate.estateUUID.uuidString

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let frame = CaptureFrame(
                    content: "tel-test-content",
                    channel: .typed,
                    room: "tel-room",
                    latticeAnchor: LatticeAnchor(udcCode: "004"),
                    addedBy: "tel-test",
                    embeddingModelID: "test-model-v1"
                )
                let drawer = try await estate.capture(frame, now: now)

                let receivedEvents = sink.events(forEstate: estateTag)
                #expect(receivedEvents.count == 1,
                    "capture(CaptureFrame) must emit exactly 1 .event sample; got \(receivedEvents.count)")

                guard let firstEvent = receivedEvents.first else {
                    Issue.record("no .event sample was emitted for estate \(estateTag)")
                    return
                }
                guard case let .event(kind, nounType, rowID, estateStr, ts) = firstEvent else {
                    Issue.record("received sample is not an .event variant: \(firstEvent)")
                    return
                }
                #expect(kind == .capture,
                    "event kind must be .capture; got \(kind)")
                #expect(nounType == Int(NounType.drawer.rawValue),
                    "nounType must be \(Int(NounType.drawer.rawValue)) (drawer); got \(nounType)")
                #expect(rowID == drawer.id,
                    "rowID must match drawer.id; got \(rowID), expected \(drawer.id)")
                #expect(estateStr == estateTag,
                    "estate must match estate UUID; got \(estateStr)")
                #expect(ts == now.timeIntervalSince1970,
                    "ts must be the caller-supplied instant")
            }
        }

        /// Tunnel capture emits exactly one StatSample.event with kind=.capture,
        /// nounType=1 (tunnel), matching rowID and estate UUID. The event ts is
        /// epoch seconds (Double, timeIntervalSince1970) from the caller's now.
        @Test("capture(TunnelCaptureFrame) emits StatSample.event with kind=.capture")
        func capture_tunnel_emits_capture_event() async throws {
            try await withIntellectusLock {
                let estate = try await makeEstate()
                let estateTag = await estate.estateUUID.uuidString

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let frame = TunnelCaptureFrame(
                    sourceWing: "wing_a", sourceRoom: "room_1",
                    targetWing: "wing_b", targetRoom: "room_2",
                    label: "relates_to",
                    addedBy: "tel-test"
                )
                let tunnel = try await estate.capture(frame, now: now)

                let receivedEvents = sink.events(forEstate: estateTag)
                #expect(receivedEvents.count == 1,
                    "capture(TunnelCaptureFrame) must emit exactly 1 .event sample; got \(receivedEvents.count)")

                guard let firstEvent = receivedEvents.first else {
                    Issue.record("no .event sample was emitted for estate \(estateTag)")
                    return
                }
                guard case let .event(kind, nounType, rowID, estateStr, ts) = firstEvent else {
                    Issue.record("received sample is not an .event variant: \(firstEvent)")
                    return
                }
                #expect(kind == .capture,
                    "event kind must be .capture; got \(kind)")
                #expect(nounType == Int(NounType.tunnel.rawValue),
                    "nounType must be \(Int(NounType.tunnel.rawValue)) (tunnel); got \(nounType)")
                #expect(rowID == tunnel.id,
                    "rowID must match tunnel.id; got \(rowID), expected \(tunnel.id)")
                #expect(estateStr == estateTag,
                    "estate must match estate UUID; got \(estateStr)")
                #expect(ts == now.timeIntervalSince1970,
                    "ts must be caller-supplied epoch seconds; got \(ts)")
            }
        }

        /// The covered add (`Estate.addDrawerCovered`) emits capture_latency_ms and
        /// capture_count, each stamped with the caller's `now` in epoch seconds:
        /// ts == 1_700_000_000.5 exactly. The parent node comes from a fixture captured
        /// before the sink is installed, so only the covered add's emission is counted.
        @Test("addDrawerCovered emits capture metrics with epoch-seconds ts")
        func capture_drawer_emits_metrics_with_epoch_seconds_timestamp() async throws {
            try await withIntellectusLock {
                let estate = try await makeEstate()
                let estateTag = await estate.store.estateUuid.uuidString
                let fixture = try await estate.capture(sampleCaptureFrame("capture-ts-parent"), now: Date(timeIntervalSince1970: 1_700_000_000))
                let now = Date(timeIntervalSince1970: 1_700_000_000.5)
                let drawer = Drawer(id: UUID().uuidString, content: "capture-ts drawer",
                                    parentNodeId: fixture.parentNodeId, addedBy: "tel-test",
                                    filedAt: now, embeddingModelID: "test-model-v1")

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                // Exercise the covered-add seam directly, without a second verb-layer event.
                try await estate.addDrawerCovered(drawer, now: now)

                for name in ["locuskit.drawer.capture_latency_ms", "locuskit.drawer.capture_count"] {
                    expectOneMetricWithTs(sink, name: name, estateTag: estateTag,
                                          ts: 1_700_000_000.5, verb: "Estate.addDrawerCovered")
                }
            }
        }

        /// Estate.consolidateTransactionally emits capture_latency_ms and capture_count,
        /// each stamped with the caller's `now` in epoch seconds: ts == 1_700_000_000.5 exactly.
        /// Fixtures are captured before the sink is installed, so only the consolidate emission is counted.
        @Test("consolidateTransactionally emits capture metrics with epoch-seconds ts")
        func consolidate_emits_metrics_with_epoch_seconds_timestamp() async throws {
            try await withIntellectusLock {
                let estate = try await makeEstate()
                let estateTag = await estate.store.estateUuid.uuidString
                var constituents: [Drawer] = []
                for index in 1...3 {
                    constituents.append(try await estate.capture(sampleCaptureFrame("constituent \(index)"), now: Date(timeIntervalSince1970: 1_700_000_000)))
                }
                let now = Date(timeIntervalSince1970: 1_700_000_000.5)
                // isVague is operational bit 20 (DrawerFeatureFlags.isVague, rawValue 1 << 20).
                let vague = Drawer(id: UUID().uuidString, content: "consolidated vague",
                                   parentNodeId: constituents[0].parentNodeId, addedBy: "fold-in-actor",
                                   filedAt: now, embeddingModelID: "test-model-v1",
                                   operationalBitmap: DrawerFeatureFlags.isVague.rawValue)

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                try await estate.consolidateTransactionally(vagueDrawer: vague,
                                                            constituentIDs: constituents.map(\.id),
                                                            addedBy: "fold-in-actor", now: now)

                for name in ["locuskit.drawer.capture_latency_ms", "locuskit.drawer.capture_count"] {
                    expectOneMetricWithTs(sink, name: name, estateTag: estateTag,
                                          ts: 1_700_000_000.5, verb: "Estate.consolidateTransactionally")
                }
            }
        }

        /// Estate.foldInTransactionally emits capture_latency_ms and capture_count,
        /// each stamped with the caller's `now` in epoch seconds: ts == 1_700_000_000.5 exactly.
        /// The prior is seeded and the constituents captured before the sink is installed,
        /// so only the fold-in emission is counted.
        @Test("foldInTransactionally emits capture metrics with epoch-seconds ts")
        func fold_in_emits_metrics_with_epoch_seconds_timestamp() async throws {
            try await withIntellectusLock {
                let estate = try await makeEstate()
                let estateTag = await estate.store.estateUuid.uuidString
                var constituents: [Drawer] = []
                for index in 1...3 {
                    constituents.append(try await estate.capture(sampleCaptureFrame("constituent \(index)"), now: Date(timeIntervalSince1970: 1_700_000_000)))
                }
                let now = Date(timeIntervalSince1970: 1_700_000_000.5)
                let parent = constituents[0].parentNodeId
                // isVague is operational bit 20 (DrawerFeatureFlags.isVague, rawValue 1 << 20).
                let prior = Drawer(id: UUID().uuidString, content: "prior vague", parentNodeId: parent,
                                   addedBy: "fold-in-actor", filedAt: now, embeddingModelID: "test-model-v1",
                                   operationalBitmap: DrawerFeatureFlags.isVague.rawValue)
                try await estate.store.addDrawer(prior, now: now)
                let v2 = Drawer(id: UUID().uuidString, content: "enlarged vague", parentNodeId: parent,
                                addedBy: "fold-in-actor", filedAt: now, embeddingModelID: "test-model-v1",
                                operationalBitmap: DrawerFeatureFlags.isVague.rawValue,
                                lineageID: prior.lineageID)

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                try await estate.foldInTransactionally(vagueV2: v2, priorVagueID: prior.id,
                                                       enlargedConstituentIDs: constituents.map(\.id),
                                                       addedBy: "fold-in-actor", now: now)

                for name in ["locuskit.drawer.capture_latency_ms", "locuskit.drawer.capture_count"] {
                    expectOneMetricWithTs(sink, name: name, estateTag: estateTag,
                                          ts: 1_700_000_000.5, verb: "Estate.foldInTransactionally")
                }
            }
        }

        /// captureBatch emits one StatSample.event per inserted row, in input order,
        /// each with kind=.capture, nounType=drawer, the row's id, and the estate tag.
        /// Frame 2 carries a captureDate far in the past. That date sets the row's
        /// filedAt, but event ts uses the caller-supplied batch clock, so all
        /// three ts values equal that instant.
        @Test("captureBatch emits one StatSample.event per row with kind=.capture")
        func capture_batch_emits_one_capture_event_per_row() async throws {
            try await withIntellectusLock {
                let estate = try await makeEstate()
                let estateTag = await estate.estateUUID.uuidString

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let f1 = sampleCaptureFrame("tel-batch-one")
                let f2 = sampleCaptureFrame("tel-batch-two",
                                            captureDate: Date(timeIntervalSince1970: 1_600_000_000))
                let f3 = sampleCaptureFrame("tel-batch-three")

                let drawers = try await estate.captureBatch([f1, f2, f3], now: now)

                let receivedEvents = sink.events(forEstate: estateTag)
                #expect(receivedEvents.count == 3,
                    "captureBatch of 3 frames must emit exactly 3 .event samples; got \(receivedEvents.count)")
                #expect(drawers.count == 3,
                    "captureBatch of 3 frames must return 3 drawers; got \(drawers.count)")
                // A count mismatch is already recorded above. Stop before indexing.
                guard receivedEvents.count == 3, drawers.count == 3 else { return }

                for (index, sample) in receivedEvents.enumerated() {
                    guard case let .event(kind, nounType, rowID, estateStr, ts) = sample else {
                        Issue.record("sample \(index) is not an .event variant: \(sample)")
                        continue
                    }
                    #expect(kind == .capture,
                        "event \(index) kind must be .capture; got \(kind)")
                    #expect(nounType == Int(NounType.drawer.rawValue),
                        "event \(index) nounType must be \(Int(NounType.drawer.rawValue)) (drawer); got \(nounType)")
                    #expect(rowID == drawers[index].id,
                        "event \(index) rowID must match drawers[\(index)].id in input order; got \(rowID), expected \(drawers[index].id)")
                    #expect(estateStr == estateTag,
                        "event \(index) estate must match estate UUID; got \(estateStr)")
                    #expect(ts == now.timeIntervalSince1970,
                        "event \(index) ts must equal the batch now even for a backdated captureDate; got \(ts)")
                }
                let timestamps = receivedEvents.map(\.ts)
                #expect(Set(timestamps).count == 1,
                    "all events of one batch must share one ts; got \(timestamps)")
            }
        }

        /// A captureBatch that throws emits no StatSample.event. Validation refuses a
        /// bad frame before any write. The store refuses a missing priorID inside the
        /// batch transaction. Events are reported only after the commit, so neither
        /// refusal reaches the sink.
        @Test("captureBatch that throws emits no StatSample.event")
        func capture_batch_refused_emits_no_capture_event() async throws {
            try await withIntellectusLock {
                let estate = try await makeEstate()
                let estateTag = await estate.estateUUID.uuidString

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                // (a) Empty content on frame 3: refused by upfront validation.
                do {
                    _ = try await estate.captureBatch([
                        sampleCaptureFrame("tel-refused-one"),
                        sampleCaptureFrame("tel-refused-two"),
                        sampleCaptureFrame(""),
                    ], now: Date(timeIntervalSince1970: 1_700_000_000))
                    Issue.record("captureBatch with empty content on frame 3 must throw invalidContent")
                } catch LocusKitError.invalidContent {
                    // expected: refused before any write
                }
                let afterEmpty = sink.events(forEstate: estateTag).count
                #expect(afterEmpty == 0,
                    "refused captureBatch (empty content) must emit no .event; got \(afterEmpty)")

                // (b) Frame 3 names a predecessor that does not exist: the store refuses
                // the whole batch with drawerNotFound.
                let missingID = UUID().uuidString
                var missingPrior = sampleCaptureFrame("tel-refused-prior")
                missingPrior.priorID = missingID
                do {
                    _ = try await estate.captureBatch([
                        sampleCaptureFrame("tel-refused-three"),
                        sampleCaptureFrame("tel-refused-four"),
                        missingPrior,
                    ], now: Date(timeIntervalSince1970: 1_700_000_000))
                    Issue.record("captureBatch with a missing priorID must throw drawerNotFound")
                } catch LocusKitError.drawerNotFound(let id) {
                    #expect(id == missingID,
                        "drawerNotFound must name the missing predecessor \(missingID); got \(id)")
                }
                let afterMissing = sink.events(forEstate: estateTag).count
                #expect(afterMissing == 0,
                    "refused captureBatch (missing priorID) must emit no .event; got \(afterMissing)")
            }
        }
    }
}
