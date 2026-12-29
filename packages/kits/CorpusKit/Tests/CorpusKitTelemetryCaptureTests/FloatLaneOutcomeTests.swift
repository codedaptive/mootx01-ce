// FloatLaneOutcomeTests.swift
//
// Float-lane telemetry captures acquire GlobalTestLock in exclusive mode.
// This file holds provider opt-out (§1); the empty-store counter (§1b) is in
// FloatLaneProviderOptOutTests.swift, and empty query,
// source removal, happy-path counters, telemetry conformance, forced store errors and
// vocab misses are in the FloatLane*Tests.swift files beside it.
// Preparation that emits takes the lock exclusively too, so this process holds no
// shared holder.
// Sink installation, measured queries and metric assertions hold the exclusive
// lock; a defer restores disabled monitoring and the no-op sink before release.
// Every suite here is nested in the serialized parent suite
// `CorpusKitTelemetryCapture` (declared in CorpusKitTelemetryCapture.swift), so
// the capture tests run one at a time instead of queueing on the lock.
//
// Shared-only and lock-free outcome checks live in the same-named file in
// CorpusKitWholeRecordDenseTests, which runs in a separate test process.

import CorpusKitTestSupport
import Foundation
import Synchronization
import Testing
import PersistenceKit
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders
import IntellectusLib
import SynapseKit
import EngramLib

// MARK: - §1 Provider opt-out (force-tested via internal seam)

extension CorpusKitTelemetryCapture {
@Suite("§1 FloatLaneOutcome — providerOptOut force-test (throwing provider)", .serialized, .scratchDirectory)
struct FloatLaneProviderOptOutForceTests {

    /// Force the providerOptOut path by injecting a throwing provider through
    /// the internal `init(storage:provider:)` seam.
    /// Expected: outcome == .unavailableProviderOptOut + dark_provider counter moves.
    @Test("throwing provider forces .unavailableProviderOptOut outcome")
    func throwingProviderForcesOptOutOutcome() async throws {
        let storage = try makeScratchStorage()
        // Use the internal test seam: inject ThrowingFloatProvider directly.
        let corpus = try await Corpus(storage: storage, provider: ThrowingFloatProvider())

        await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let outcome = await corpus.floatNearest(query: "provider opt-out force test", limit: 5)

            // Provider throws on embedFloat → .unavailableProviderOptOut.
            if case .unavailableProviderOptOut = outcome {
                // Expected — pass.
            } else {
                Issue.record("expected .unavailableProviderOptOut from throwing provider, got \(outcome)")
            }

            // dark_provider counter must have moved exactly once.
            let darkProvider = sink.count(name: "corpus.float_lane.dark_provider")
            #expect(darkProvider == 1,
                "corpus.float_lane.dark_provider must be emitted once; got \(darkProvider)")
            // dark_no_rows must NOT move — provider threw before the store was reached.
            #expect(sink.count(name: "corpus.float_lane.dark_no_rows") == 0,
                "dark_no_rows must be 0 when provider throws; store was not reached")
            #expect(sink.count(name: "corpus.float_lane.store_error") == 0,
                "store_error must not be emitted on opt-out path")
            #expect(sink.count(name: "corpus.float_lane.hit") == 0,
                "hit counter must not move on opt-out path")
        }
    }

    /// dark_provider counter must NOT be emitted when monitoring is disabled.
    @Test("dark_provider counter not emitted when monitoring disabled")
    func darkProviderNotEmittedWhenMonitoringOff() async throws {
        let storage = try makeScratchStorage()
        let corpus = try await Corpus(storage: storage, provider: ThrowingFloatProvider())

        await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(false)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            _ = await corpus.floatNearest(query: "monitoring disabled test", limit: 5)

            #expect(sink.count(name: "corpus.float_lane.dark_provider") == 0,
                "dark_provider must not be emitted when monitoring is disabled")
        }
    }
}
}
