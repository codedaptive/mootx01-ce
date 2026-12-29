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

// MARK: - §6 Store-error force-test

// The storeError outcome fires when findNearestFloat throws unexpectedly.
// The _testForceFloatStoreError internal hook simulates this by making the
// actor's next floatNearest call return .storeError without touching the store.
// This is the least-invasive seam: no SynapseKit changes, no SQL corruption,
// no mock VectorStore. Documented as test-only in the Corpus source.
//
// Gate criteria:
//  - outcome == .storeError
//  - corpus.float_lane.store_error counter moves exactly once (monitoring on)
//  - corpus.float_lane.store_error NOT emitted when monitoring off
//  - The call degrades (returns .storeError) rather than throwing

extension CorpusKitTelemetryCapture {
@Suite("§6 FloatLaneOutcome — storeError force-test", .serialized, .scratchDirectory)
struct FloatLaneStoreErrorTests {

    /// Force the storeError path using the internal test hook.
    /// Expected: .storeError outcome + store_error counter emitted once.
    @Test("forced store error produces .storeError outcome and store_error counter")
    func forcedStoreErrorProducesCorrectOutcome() async throws {
        let corpus = try await makeFloatCorpus()
        // Inject the store error before the query.
        struct SyntheticStoreError: Error, CustomStringConvertible {
            var description: String { "SyntheticStoreError: test-injected store failure" }
        }
        await corpus._testForceFloatStoreError(SyntheticStoreError())

        await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let outcome = await corpus.floatNearest(query: "store error force test", limit: 5)

            // Must degrade to .storeError, not throw.
            if case .storeError = outcome {
                // Expected — pass.
            } else {
                Issue.record("expected .storeError from forced hook, got \(outcome)")
            }

            // store_error counter must have moved exactly once.
            let errCount = sink.count(name: "corpus.float_lane.store_error")
            #expect(errCount == 1,
                "corpus.float_lane.store_error must be emitted once; got \(errCount)")

            // Dark and hit counters must NOT move.
            #expect(sink.count(name: "corpus.float_lane.dark_provider") == 0)
            #expect(sink.count(name: "corpus.float_lane.dark_no_rows") == 0)
            #expect(sink.count(name: "corpus.float_lane.hit") == 0)
        }
    }

    /// store_error counter must NOT be emitted when monitoring is disabled.
    @Test("store_error counter not emitted when monitoring disabled")
    func storeErrorCounterNotEmittedWhenMonitoringOff() async throws {
        let corpus = try await makeFloatCorpus()
        struct SyntheticStoreError: Error {}
        await corpus._testForceFloatStoreError(SyntheticStoreError())

        await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(false)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let outcome = await corpus.floatNearest(query: "store error monitoring off", limit: 5)

            // Outcome is still .storeError (the hook fires regardless of monitoring).
            if case .storeError = outcome {
                // Expected — pass.
            } else {
                Issue.record("expected .storeError even with monitoring off, got \(outcome)")
            }

            // Counter must NOT have been emitted (monitoring was off).
            #expect(sink.count(name: "corpus.float_lane.store_error") == 0,
                "store_error counter must not be emitted when monitoring is disabled")
        }
    }

}
}
