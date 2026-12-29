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

// MARK: - §3 No float rows (source removed)

extension CorpusKitTelemetryCapture {
@Suite("§3 FloatLaneOutcome — no float rows after remove", .serialized, .scratchDirectory)
struct FloatLaneNoFloatRowsTests {

    /// Float-capable provider + ingest + remove → float rows deleted → subsequent
    /// floatNearest must produce .unavailableNoFloatRows (not .hits).
    /// This tests the code path where the source-aggregation loop produces an
    /// empty by-source map (all chunk UUIDs removed from chunkSourceMap).
    @Test("float-capable provider after source remove produces unavailableNoFloatRows")
    func removeSourceProducesNoFloatRows() async throws {
        let corpus = try await makeFloatCorpus()
        try await GlobalTestLock.shared.withLock {
            try await corpus.ingest(
                "Dense float lane remove test fixture content.",
                sourceID: "doc-remove",
                now: fixedNow
            )
            // Remove the only source so chunkSourceMap is empty.
            try await corpus.remove(sourceID: "doc-remove")
        }
        await GlobalTestLock.shared.withLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let outcome = await corpus.floatNearest(query: "float lane test", limit: 5)

            if case .unavailableNoFloatRows = outcome {
                // Expected — pass.
            } else {
                Issue.record("expected .unavailableNoFloatRows after remove, got \(outcome)")
            }

            let noRows = sink.count(name: "corpus.float_lane.dark_no_rows")
            #expect(noRows == 1,
                "corpus.float_lane.dark_no_rows must be emitted once after remove; got \(noRows)")
            #expect(sink.count(name: "corpus.float_lane.hit") == 0,
                "hit counter must not move after source remove")
        }
    }
}
}
