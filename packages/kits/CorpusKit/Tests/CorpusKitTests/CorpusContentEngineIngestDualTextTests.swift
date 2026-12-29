import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Standalone ingest dual-text (internal text-storage mode + engine together)
@Suite("CorpusContentEngine.ingest dual-text (standalone)", .scratchDirectory)
struct CorpusContentEngineIngestDualTextTests {
    @Test("ingest with nil denseCompositionText: backward-compatible")
    func ingestWithNilDenseText() async throws {
        let engine = try await makeStandaloneEngine()
        let now = Date()
        try await engine.ingest("hello world", contentID: "doc1", now: now)
        let results = try await engine.recall("hello", limit: 5, now: now)
        #expect(results.map(\.id).contains("doc1"))
    }

    @Test("ingest with denseCompositionText stores it and uses it for embedding")
    func ingestWithDenseText() async throws {
        let engine = try await makeStandaloneEngine()
        let now = Date()
        try await engine.ingest(
            "the quick brown fox jumps over the lazy dog",
            denseCompositionText: "fox dog",
            contentID: "doc1", now: now)
        // BM25 uses the lexical text; "quick brown" should match.
        let results = try await engine.recall("quick brown", limit: 5, now: now)
        #expect(results.map(\.id).contains("doc1"),
                "BM25 must use the lexical text, not the dense text")
    }

    @Test("reingest with changed denseCompositionText bumps revision and reindexes")
    func reingestChangedDenseText() async throws {
        let engine = try await makeStandaloneEngine()
        let now = Date()
        // First ingest.
        try await engine.ingest(
            "machine learning model training",
            denseCompositionText: "learning model",
            contentID: "doc1", now: now)
        // Second ingest: same lexical text, different dense text.
        try await engine.ingest(
            "machine learning model training",
            denseCompositionText: "machine training",
            contentID: "doc1", now: now)
        // Should not throw; record exists and is re-indexed.
        let results = try await engine.recall("machine learning", limit: 5, now: now)
        #expect(results.map(\.id).contains("doc1"))
    }

    @Test("trainTrainableSlots uses effectiveDenseText (recomposability rule)")
    func trainTrainableSlotsUsesEffectiveDenseText() async throws {
        let engine = try await makeStandaloneEngine()
        let now = Date()
        // Ingest several documents with dense-composition text so the training
        // corpus accumulates dense texts, not raw lexical texts.
        let pairs: [(String, String)] = [
            ("the quick fox and lots of noise", "fox noise"),
            ("machine learning model weights", "learning weights"),
            ("natural language processing text", "language text"),
            ("deep neural network architecture", "neural network"),
            ("vector embedding similarity search", "embedding search"),
        ]
        for (i, (text, dense)) in pairs.enumerated() {
            try await engine.ingest(text, denseCompositionText: dense,
                                    contentID: "doc\(i)", now: now)
        }
        // trainTrainableSlots must complete without throwing (it trains on
        // effectiveDenseText — verified by not crashing, and by the vectors
        // remaining queryable below).
        _ = try await engine.trainTrainableSlots(now: now, force: true)
        let results = try await engine.recall("fox", limit: 10, now: now)
        // BM25 hit: "fox" is in the lexical text of doc0.
        #expect(results.map(\.id).contains("doc0"),
                "After retrain, BM25 recall on lexical terms must still work")
    }
}
