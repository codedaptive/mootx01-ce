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

// MARK: - §4 Happy path

extension CorpusKitTelemetryCapture {
@Suite("§4 FloatLaneOutcome — happy path", .serialized, .scratchDirectory)
struct FloatLaneHappyPathTests {

    /// Float-capable provider + ingested document → outcome .hits with ≥1 result.
    /// The hit counter must move.
    @Test("float-capable provider with ingested document produces hits outcome")
    func ingestedDocumentProducesHits() async throws {
        let corpus = try await makeFloatCorpus()
        try await GlobalTestLock.shared.withLock {
            try await corpus.ingest(
                "The dense float lane produces cosine-ranked hits via pooled embeddings.",
                sourceID: "doc-float-1",
                now: fixedNow
            )
        }

        await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let outcome = await corpus.floatNearest(query: "float embeddings", limit: 5)

            if case .hits(let results) = outcome {
                #expect(!results.isEmpty,
                    ".hits must contain at least one result after ingest")
                // Every hit must have a non-empty itemID.
                #expect(results.allSatisfy { !$0.itemID.isEmpty },
                    "every hit itemID must be non-empty")
            } else {
                Issue.record("expected .hits outcome after ingest, got \(outcome)")
            }

            // hit counter must have moved.
            let hit = sink.count(name: "corpus.float_lane.hit")
            #expect(hit == 1,
                "corpus.float_lane.hit must be emitted once on the happy path; got \(hit)")

            // No dark or error counters.
            #expect(sink.count(name: "corpus.float_lane.dark_provider") == 0)
            #expect(sink.count(name: "corpus.float_lane.dark_no_rows") == 0)
            #expect(sink.count(name: "corpus.float_lane.store_error") == 0)
        }
    }

}
}
