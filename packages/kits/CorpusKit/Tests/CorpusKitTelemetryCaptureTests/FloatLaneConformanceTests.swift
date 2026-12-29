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

// MARK: - §5 Conformance

extension CorpusKitTelemetryCapture {
@Suite("§5 FloatLaneOutcome — conformance (results unchanged by telemetry)", .serialized, .scratchDirectory)
struct FloatLaneConformanceTests {

    /// floatNearest must return the same outcome structure whether monitoring
    /// is on or off. Telemetry must not alter result content or ordering.
    @Test("floatNearest outcome is identical with monitoring disabled and enabled")
    func outcomeBitmapIsUnchangedByTelemetry() async throws {
        let storage = try makeScratchStorage()
        let corpus = try await Corpus(
            storage: storage,
            // StableFloatProvider: vector magnitude depends on text length,
            // producing distinguishably different vectors for different texts.
            model: .randomIndexing(provider: StableFloatProvider())
        )

        let offOutcome = Mutex<FloatLaneOutcome>(.emptyQuery)
        try await GlobalTestLock.shared.withLock {
            try await corpus.ingest(
                "Conformance: telemetry must not alter floatNearest results.",
                sourceID: "doc-conformance",
                now: fixedNow
            )

            // Run with monitoring OFF.
            let outcome = await corpus.floatNearest(query: "telemetry results", limit: 5)
            offOutcome.withLock { $0 = outcome }

        }

        // Run with monitoring ON.
        await GlobalTestLock.shared.withLock {
            let outcomeOff = offOutcome.withLock { $0 }
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let outcomeOn = await corpus.floatNearest(query: "telemetry results", limit: 5)

            // Both outcomes must have the same variant and same hit count.
            switch (outcomeOff, outcomeOn) {
            case (.hits(let off), .hits(let on)):
                #expect(off.count == on.count,
                    "hit count must be identical on/off; off=\(off.count) on=\(on.count)")
                for i in 0..<off.count {
                    #expect(off[i].itemID == on[i].itemID,
                        "hit[\(i)].itemID must match; off=\(off[i].itemID) on=\(on[i].itemID)")
                }
            case (.unavailableProviderOptOut, .unavailableProviderOptOut): break
            case (.unavailableNoFloatRows, .unavailableNoFloatRows): break
            case (.emptyQuery, .emptyQuery): break
            default:
                Issue.record("outcome variant mismatch: off=\(outcomeOff) on=\(outcomeOn)")
            }

            // When monitoring was on, at least some metric must have been emitted
            // (either hit or dark — verifies monitoring was actually active).
            #expect(sink.samples.count > 0,
                "at least one metric must be emitted when monitoring is enabled")
        }
    }
}
}
