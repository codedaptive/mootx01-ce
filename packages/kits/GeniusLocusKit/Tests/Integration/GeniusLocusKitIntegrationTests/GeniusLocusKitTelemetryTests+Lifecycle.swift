import Foundation
import Testing
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// GLKTelemetrySuite §4: quiesce emits quiesced; drain emits draining then quiesced.

extension GLKTelemetrySuite {
    // MARK: - §4 Lifecycle transitions

    @Suite("§4 GLKTelemetry — lifecycle transitions")
    struct LifecycleTests {

        /// quiesce() emits a mount_state_transition with state=quiesced.
        @Test("quiesce emits quiesced transition when monitoring is enabled")
        func quiesceEmitsQuiescedTransition() async throws {
            try await withIntellectusLock {
                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                try await kit.quiesce(handle)

                let transitions = sink.metrics(
                    named: "geniuslocus.estate.mount_state_transition", estateID: handle.estateUUID)
                let quiescedTransitions = transitions.filter {
                    if case let .metric(_, _, tags, _) = $0 { return tags["state"] == "quiesced" }
                    return false
                }
                #expect(quiescedTransitions.count == 1,
                    "quiesce() must emit exactly 1 quiesced transition for this estate; got \(quiescedTransitions.count)")
            }
        }

        /// drain() emits mount_state_transition with state=draining then state=quiesced.
        @Test("drain emits draining then quiesced transitions when monitoring is enabled")
        func drainEmitsDrainingThenQuiescedTransitions() async throws {
            try await withIntellectusLock {
                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                try await kit.drain(handle)

                let transitions = sink.metrics(
                    named: "geniuslocus.estate.mount_state_transition", estateID: handle.estateUUID)
                let drainingTransitions = transitions.filter {
                    if case let .metric(_, _, tags, _) = $0 { return tags["state"] == "draining" }
                    return false
                }
                let quiescedTransitions = transitions.filter {
                    if case let .metric(_, _, tags, _) = $0 { return tags["state"] == "quiesced" }
                    return false
                }
                #expect(drainingTransitions.count == 1,
                    "drain() must emit 1 draining transition for this estate; got \(drainingTransitions.count)")
                #expect(quiescedTransitions.count == 1,
                    "drain() must emit 1 quiesced transition for this estate; got \(quiescedTransitions.count)")
            }
        }
    }
}
