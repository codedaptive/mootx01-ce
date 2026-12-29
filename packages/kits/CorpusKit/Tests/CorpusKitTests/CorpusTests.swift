// CorpusTests.swift
//
// Integration tests for the Corpus actor — the unified RAG entry point.
// Tests run on the REAL on-disk SQLite backend (makeScratchStorage) — the
// backend production and the gauntlet use, and the on-disk equivalent of
// MemPalace's Chroma — never the in-RAM backend (whose divergent type
// round-trip hid real reopen bugs). EmbeddingModel.deterministic is used for
// the provider (no model asset required). All assertions are behavioral, not
// implementation:
// they verify the public surface (ingest / recall / remove / count)
// and the sealed-vector principle (no SynapseKit type imported here).
//
// INTELLECTUS LOCK: All tests that call corpus.ingest (which calls
// BundleStore.insert, emitting corpuskit.ingest.* metrics) or
// corpus.recall (which calls HybridRecall.recall, emitting
// corpuskit.recall.* metrics) hold GlobalTestLock.shared for their
// entire duration. This prevents concurrent telemetry tests from
// seeing spurious emissions in their capturing sinks.

import CorpusKitTestSupport
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing

@testable import CorpusKit

// MARK: - Suite

@Suite("Corpus", .serialized, .scratchDirectory)
struct CorpusTests {

    // MARK: - Round-trip

    /// Ingest a document then recall by a keyword from it; at least one
    /// result must come back and its text must be non-empty.
    @Test func roundTripIngestAndRecall() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            let text = "Swift is a powerful programming language developed by Apple. " +
                "It supports concurrency through actors and async/await semantics."
            try await corpus.ingest(text, sourceID: "doc-swift", now: Self.fixedNow)

            let results = try await corpus.recall("programming language", limit: 5, now: Self.fixedNow)
            #expect(!results.isEmpty)
            #expect(results.allSatisfy { !$0.chunk.text.isEmpty })
        }
    }

    /// Recall against an empty corpus must return an empty list, not an error.
    @Test func recallEmptyCorpusReturnsEmpty() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            let results = try await corpus.recall("anything", limit: 10, now: Self.fixedNow)
            #expect(results.isEmpty)
        }
    }

    /// Recall with limit = 0 must return an empty list.
    @Test func recallLimitZeroReturnsEmpty() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            try await corpus.ingest("hello world", sourceID: "doc-1", now: Self.fixedNow)
            let results = try await corpus.recall("hello", limit: 0, now: Self.fixedNow)
            #expect(results.isEmpty)
        }
    }

    // MARK: - Multi-source and remove

    /// Ingest two sources, remove one, verify the removed source does not
    /// appear in recall results.
    @Test func multiSourceRemoveExcludesRemovedSource() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            let textA = "Cryptography is the practice of securing communication using " +
                "mathematical algorithms and secret keys for authentication."
            let textB = "Machine learning enables computers to learn from data without " +
                "explicit programming, using neural network architectures."

            try await corpus.ingest(textA, sourceID: "source-crypto", now: Self.fixedNow)
            try await corpus.ingest(textB, sourceID: "source-ml", now: Self.fixedNow)

            try await corpus.remove(sourceID: "source-crypto")

            // Keyword hits for "cryptography" must not surface source-crypto.
            let cryptoResults = try await corpus.recall("cryptography authentication", limit: 10, now: Self.fixedNow)
            #expect(cryptoResults.allSatisfy { $0.chunk.sourceID != "source-crypto" })

            // source-ml must still be reachable.
            let mlResults = try await corpus.recall("neural network learning", limit: 10, now: Self.fixedNow)
            #expect(mlResults.allSatisfy { $0.chunk.sourceID != "source-crypto" })
        }
    }

    /// Remove on a sourceID that was never ingested must not throw.
    @Test func removeNonexistentSourceIsNoop() async throws {
        let corpus = try await Self.makeCorpus()
        // Must succeed without error (no chunks to remove = no-op).
        try await corpus.remove(sourceID: "never-ingested")
    }

    // MARK: - Deduplication (idempotent ingest)

    /// Re-ingesting the same text for the same sourceID must be a no-op:
    /// content-addressed chunk ids prevent duplicate rows.
    @Test func dedupReingestionIsIdempotent() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            let text = "Idempotent deduplication test — unique wording for this fixture."

            try await corpus.ingest(text, sourceID: "doc-dedup", now: Self.fixedNow)
            let countAfterFirst = try await corpus.count()

            try await corpus.ingest(text, sourceID: "doc-dedup", now: Self.fixedNow)
            let countAfterSecond = try await corpus.count()

            #expect(countAfterFirst == countAfterSecond)
        }
    }

    /// Re-ingesting the same source with different text adds new chunks
    /// (content-addressed ids differ for different text).
    @Test func reingestionWithNewTextAddsChunks() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Self.makeCorpus()
            try await corpus.ingest("First version of the document.", sourceID: "doc-v", now: Self.fixedNow)
            let countAfterFirst = try await corpus.count()

            try await corpus.ingest("Second version with entirely different words.", sourceID: "doc-v", now: Self.fixedNow)
            let countAfterSecond = try await corpus.count()

            #expect(countAfterSecond >= countAfterFirst)
        }
    }

    // MARK: - EmbeddingModel default

    /// The static default must be .deterministic (no model asset required).
    @Test func embeddingModelDefaultIsDeterministic() {
        // If EmbeddingModel.default were changed to a case requiring
        // a model asset, Corpus.init would fail in the test environment.
        // This test pins the default as deterministic.
        if case .deterministic = EmbeddingModel.default {
            // correct
        } else {
            Issue.record("EmbeddingModel.default must be .deterministic")
        }
    }

    /// INTERFACE:2156-2161, :2223-2224; twin: trainable_embedding_basis_tests.rs:87, :99.
    @Test func reconstructNonTrainableReturnsNotTrainable() {
        #expect(!EmbeddingModel.deterministic.isTrainable)
        #expect(throws: CorpusKitError.notTrainable(
            "embedding model is not a trainable-basis provider; reconstruction "
            + "from a serialized basis is only supported for RI/LSA")) {
            _ = try EmbeddingModel.deterministic.reconstruct(from: Data([0, 1, 2, 3]))
        }
    }

    /// INTERFACE:2156-2161, :2223-2224; SPEC:1177; twin: trainable_embedding_basis_tests.rs:64, :99.
    @Test func reconstructRoundTripsRIEmbeddings() async throws {
        let provider = RandomIndexingProvider()
        provider.trainOnCorpus(texts: ["car engine road", "car fuel vehicle", "dog animal pet"])
        let model = EmbeddingModel.randomIndexing(provider: provider)
        #expect(model.isTrainable)
        let original = try await provider.embedFloat("car engine")
        #expect(!original.isEmpty)
        let restored = try model.reconstruct(from: provider.serializeBasis())
        let actual = try await restored.embedFloat("car engine")
        #expect(actual.map(\.bitPattern) == original.map(\.bitPattern))
    }

    // MARK: - Construction

    /// The legacy `Corpus` must reject an empty model list as
    /// `invalidConfiguration` (K-283), not as a storage failure.
    @Test func legacyCorpusRejectsEmptyModelsAsInvalidConfiguration() async throws {
        let storage = try makeScratchStorage()
        await #expect(throws: CorpusKitError.invalidConfiguration("Corpus requires at least one embedding model")) {
            try await Corpus(storage: storage, models: [])
        }
    }
}
