// CorpusTests: count tests. The suite and its traits are declared in CorpusTests.swift.

import CorpusKitTestSupport
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

extension CorpusTests {
    // MARK: - Count
    /// An empty corpus has count 0.
    @Test func countInitiallyZero() async throws {
        let corpus = try await Self.makeCorpus()
        let n = try await corpus.count()
        #expect(n == 0)
    }

    /// Count increases after ingestion and reflects stored chunk count.
    @Test func countIncreasesAfterIngest() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            try await corpus.ingest("First document text.", sourceID: "doc-1", now: Self.fixedNow)
            let n = try await corpus.count()
            #expect(n >= 1)
        }
    }

    /// Count excludes removed sources. BundleStore is append-only so the chunk
    /// rows survive, but `count()` reports live recall content only, so removing
    /// the sole source drops the count to zero. Re-ingesting reactivates it.
    @Test func countExcludesRemovedSource() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            try await corpus.ingest("Some content for removal test.", sourceID: "src-x", now: Self.fixedNow)
            let beforeRemove = try await corpus.count()
            #expect(beforeRemove >= 1)
            try await corpus.remove(sourceID: "src-x")
            #expect(try await corpus.count() == 0, "removed source must not be counted")
            // Re-ingesting the same source reactivates it.
            try await corpus.ingest("Some content for removal test.", sourceID: "src-x", now: Self.fixedNow)
            #expect(try await corpus.count() == beforeRemove, "re-ingest reactivates the source")
        }
    }

    /// A reindex after remove must NOT resurrect the
    /// removed source. The chunks table is append-only, so reindex reads from it;
    /// it must use ACTIVE chunks only, or the removed source reappears in recall
    /// (the auto-reindex daemon makes this a normal-operation hazard).
    @Test func reindexDoesNotResurrectRemovedSource() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            let textA = "Cryptography secures communication using mathematical algorithms and keys."
            let textB = "Machine learning trains neural networks on data without explicit rules."
            try await corpus.ingest(textA, sourceID: "source-crypto", now: Self.fixedNow)
            try await corpus.ingest(textB, sourceID: "source-ml", now: Self.fixedNow)

            try await corpus.remove(sourceID: "source-crypto")
            // Reindex (the path the auto-reindex daemon takes) must keep it gone.
            try await corpus.reindex(now: Self.fixedNow)

            let results = try await corpus.recall("cryptography authentication keys", limit: 10, now: Self.fixedNow)
            #expect(results.allSatisfy { $0.chunk.sourceID != "source-crypto" },
                    "reindex must not resurrect the removed source")
            // source-ml survives the reindex.
            let mlResults = try await corpus.recall("neural network learning data", limit: 10, now: Self.fixedNow)
            #expect(mlResults.contains { $0.chunk.sourceID == "source-ml" },
                    "non-removed source must survive reindex")
        }
    }

    /// Batch import path: same as the non-batch resurrection test, but the sources
    /// arrive via `ingestBatch` (the drain path). Confirms that a removed source
    /// is not resurrected on the batch path.
    @Test func batchImportReindexDoesNotResurrectRemovedSource() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            try await corpus.ingestBatch([
                (text: "Cryptography secures communication using mathematical algorithms and keys.",
                 sourceID: "source-crypto", now: Self.fixedNow),
                (text: "Machine learning trains neural networks on data without explicit rules.",
                 sourceID: "source-ml", now: Self.fixedNow),
            ])
            try await corpus.remove(sourceID: "source-crypto")
            try await corpus.reindex(now: Self.fixedNow)

            let results = try await corpus.recall("cryptography authentication keys", limit: 10, now: Self.fixedNow)
            #expect(results.allSatisfy { $0.chunk.sourceID != "source-crypto" },
                    "batch-imported removed source must not resurrect on reindex")
            let mlResults = try await corpus.recall("neural network learning data", limit: 10, now: Self.fixedNow)
            #expect(mlResults.contains { $0.chunk.sourceID == "source-ml" },
                    "non-removed batch-imported source must survive reindex")
        }
    }
}
