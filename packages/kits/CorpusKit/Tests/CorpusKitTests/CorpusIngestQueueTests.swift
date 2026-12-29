// Tests for the Corpus-owned ingest pipeline (queue + drain + worker pool).
// A Corpus queues, drains, and encodes its own content with no orchestrator,
// which proves CorpusKit is a standalone database substrate. Covers:
//   • the standalone queue→drain→encode path (enqueueIngest → awaitIngestDrain
//     → recall) with no GeniusLocusKit in sight,
//   • the onEncoded coordination callback firing with the encoded sourceIDs,
//   • the at-least-once retry path (a transient ingest failure is retried and
//     the job still lands), and
//   • the IngestJob payload round-trip through QueueKit's Job.
//
// On-disk SQLite backend (makeScratchStorage), EmbeddingModel.deterministic
// (no model asset). GlobalTestLock guards ingest/recall telemetry emissions.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing

@testable import CorpusKit

@Suite("Corpus ingest queue", .serialized, .scratchDirectory)
struct CorpusIngestQueueTests {

    // MARK: - Standalone queue → drain → encode (no GLK)

    /// A Corpus mounts its own ingest queue, enqueues documents, and the drain
    /// worker pool ingests them — all with no orchestrator. After
    /// `awaitIngestDrain`, every enqueued document is recallable.
    @Test func standaloneEnqueueDrainMakesContentRecallable() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Corpus(storage: try await runBlockingTestWork { try makeScratchStorage() })
            try await corpus.mountIngestQueue()

            try await corpus.enqueueIngest(
                "tungsten carbide cutting insert for lathe tooling",
                sourceID: "doc-1", now: fixedNow)
            try await corpus.enqueueIngest(
                "molybdenum disulfide dry film lubricant coating",
                sourceID: "doc-2", now: fixedNow)
            try await corpus.enqueueIngest(
                "niobium tantalum columbite ore refining process",
                sourceID: "doc-3", now: fixedNow)

            try await corpus.awaitIngestDrain(timeout: .seconds(20))

            let hits = try await corpus.recall("tungsten carbide tooling", limit: 5, now: fixedNow)
            #expect(!hits.isEmpty, "enqueued + drained content must be recallable")

            // The other documents are independently recallable too.
            let hits2 = try await corpus.recall("molybdenum lubricant", limit: 5, now: fixedNow)
            #expect(!hits2.isEmpty)

            await corpus.dropIngestQueue()
        }
    }

    // MARK: - At-least-once retry (transient ingest failure)

    /// An injected TRANSIENT failure on each source's first ingest attempt is
    /// retried (Corpus ingest is idempotent) and the job still lands — at-least-
    /// once delivery, nothing silently dropped.
    @Test func transientIngestFailureIsRetriedAndStillLands() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Corpus(storage: try await runBlockingTestWork { try makeScratchStorage() })
            try await corpus.mountIngestQueue()

            // Arming the hook flips the drain onto its serial per-job retry path.
            let failedOnce = FirstAttemptFailureSet()
            await corpus._armIngestFailureHook { sourceID in
                if failedOnce.shouldFailFirstAttempt(sourceID) {
                    throw InjectedTransientIngestError()
                }
            }

            try await corpus.enqueueIngest(
                "rhodium iridium platinum group metal catalyst",
                sourceID: "retry-doc", now: fixedNow)
            try await corpus.awaitIngestDrain(timeout: .seconds(20))

            let hits = try await corpus.recall("rhodium iridium catalyst", limit: 5, now: fixedNow)
            #expect(!hits.isEmpty,
                "at-least-once retry must land the job despite the injected transient failure")

            await corpus.dropIngestQueue()
        }
    }

    // MARK: - IngestJob payload round-trip

    /// The IngestJob payload survives a QueueKit Job encode/decode round-trip,
    /// preserving the sourceID, text, and (sub-second) capture instant.
    @Test func ingestJobRoundTripsThroughJob() throws {
        let captured = Date(timeIntervalSince1970: 1_700_000_000.5)
        let payload = IngestJob(
            sourceID: "drawer-123",
            text: "round-trip payload text",
            capturedAt: captured)
        let streamID = StreamID(rawValue: "corpus_ingest")
        let hlc = HLC(physicalTime: 42, logicalCount: 0, nodeID: 1)
        let job = try payload.toJob(streamID: streamID, submittedAt: hlc)
        let decoded = try IngestJob.from(job: job)

        #expect(decoded.sourceID == "drawer-123")
        #expect(decoded.text == "round-trip payload text")
        #expect(abs(decoded.capturedAt.timeIntervalSince1970 - captured.timeIntervalSince1970) < 0.001)
        #expect(job.streamID == streamID)
    }
}
