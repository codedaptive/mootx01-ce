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

// MARK: - §2 Empty query / zero limit

extension CorpusKitTelemetryCapture {
@Suite("§2 FloatLaneOutcome — empty query", .serialized, .scratchDirectory)
struct FloatLaneEmptyQueryTests {


    /// Empty query must not emit any telemetry (guard fires before store access).
    @Test("empty query emits no telemetry")
    func emptyQueryNoTelemetry() async throws {
        let corpus = try await makeDeterministicCorpus()

        await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            _ = await corpus.floatNearest(query: "", limit: 10)

            // No float_lane.* counter should move for an empty query.
            let total = sink.samples.filter {
                if case let .metric(n, _, _, _) = $0 { return n.hasPrefix("corpus.float_lane.") }
                return false
            }.count
            #expect(total == 0,
                "empty query must emit zero corpus.float_lane.* counters; got \(total)")
        }
    }
}
}
