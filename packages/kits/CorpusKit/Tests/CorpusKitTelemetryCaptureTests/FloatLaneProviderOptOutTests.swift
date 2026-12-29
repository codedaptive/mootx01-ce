// FloatLaneProviderOptOutTests.swift
//
// Float-lane telemetry captures acquire GlobalTestLock in exclusive mode.
// This file holds the empty-store counter (§1b); provider opt-out (§1) is in
// FloatLaneOutcomeTests.swift, and empty query, source removal, happy-path counters,
// telemetry conformance, forced store errors and vocab misses are in the
// FloatLane*Tests.swift files beside it.
// Preparation that emits takes the lock exclusively too, so this process holds no
// shared holder.
// Sink installation, measured queries and metric assertions hold the exclusive
// lock; a defer restores disabled monitoring and the no-op sink before release.
// Every suite here is nested in the serialized parent suite
// `CorpusKitTelemetryCapture` (declared in CorpusKitTelemetryCapture.swift), so
// the capture tests run one at a time instead of queueing on the lock.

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

// MARK: - §1b Provider opt-out (empty corpus — dark_no_rows path, dark_provider == 0)
//
// Verifies that the deterministic provider (which supports embedFloat) produces
// .unavailableNoFloatRows on an empty corpus, not .unavailableProviderOptOut.
// Also confirms that dark_provider == 0 in this path — distinguishing the two
// dark outcomes is essential for observability.

extension CorpusKitTelemetryCapture {
@Suite("§1b FloatLaneOutcome — dark_no_rows path (empty corpus, provider supports float)", .serialized, .scratchDirectory)
struct FloatLaneProviderOptOutTests {

    /// Deterministic corpus with no ingested documents: embedFloat succeeds but
    /// findNearestFloat returns empty → outcome must be .unavailableNoFloatRows.
    /// The dark_no_rows counter must move; dark_provider must be 0 (provider did
    /// not throw — only the store had no rows).
    @Test("deterministic provider on empty corpus produces unavailableNoFloatRows")
    func deterministicEmptyCorpusProducesNoFloatRows() async throws {
        let corpus = try await makeDeterministicCorpus()

        await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let outcome = await corpus.floatNearest(query: "test query", limit: 10)

            // deterministic provider returns floats, but corpus is empty → noFloatRows.
            if case .unavailableNoFloatRows = outcome {
                // Expected outcome — pass.
            } else {
                Issue.record("expected .unavailableNoFloatRows for empty corpus, got \(outcome)")
            }

            // dark_no_rows counter must have moved; dark_provider must NOT.
            let noRows = sink.count(name: "corpus.float_lane.dark_no_rows")
            #expect(noRows == 1,
                "corpus.float_lane.dark_no_rows must be emitted once; got \(noRows)")
            #expect(sink.count(name: "corpus.float_lane.dark_provider") == 0,
                "dark_provider must not move when provider supports embedFloat")
            #expect(sink.count(name: "corpus.float_lane.store_error") == 0,
                "store_error must not be emitted on noFloatRows path")
            #expect(sink.count(name: "corpus.float_lane.hit") == 0,
                "hit counter must not move on noFloatRows path")
        }
    }

}
}
