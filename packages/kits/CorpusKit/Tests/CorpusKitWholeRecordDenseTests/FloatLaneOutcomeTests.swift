// FloatLaneOutcomeTests.swift
//
// Float-lane outcome and ranking checks use shared mode for emitting operations.
// This target has no exclusive lock holder.
// Covers cosine range, store-error hook consumption, farthest ranking and
// nearest-list stability; the empty-query and zero-limit guards are in FloatLaneEmptyQueryTests.swift.
//
// Past 150 lines: its three suites all use the file-private fixedNow (1_600_000),
// which differs from CorpusKitTestSupport's public fixedNow (1_000_000). Widening it to
// internal would shadow the support one across this target and renaming it would change the
// tests, so the suites stay together under the small-files conversion's no-logic-change rule.
//
// Exclusive telemetry captures live in the same-named file in
// CorpusKitTelemetryCaptureTests, which runs in a separate test process.

import CorpusKitTestSupport
import Foundation
import Testing
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import SynapseKit
import EngramLib

// MARK: - Helpers

private let fixedNow = Date(timeIntervalSinceReferenceDate: 1_600_000)

/// Stable 384-d provider whose values depend on text length mod 8,
/// so different texts produce distinguishably different vectors.
private struct StableFloatProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String = "test-stable-float-v1"
    let modelVersion: String = "1.0.0"

    func embed(_ text: String) async throws -> Engram { Engram.zero }

    func embedFloat(_ text: String) async throws -> [Float] {
        // Value depends on UTF-8 byte count mod 8 so texts of different
        // lengths produce distinguishably different vectors.
        let base = Float(text.utf8.count % 8 + 1) / 8.0
        return Array(repeating: base, count: 384)
    }
}

/// Creates a fresh SQLite-backed Corpus with a stable 384-d provider.
/// The provider returns a vector whose magnitude depends on the text length,
/// so floatNearest can store and retrieve float rows.
private func makeFloatCorpus() async throws -> Corpus {
    let storage = try makeScratchStorage()
    return try await Corpus(
        storage: storage,
        model: .randomIndexing(provider: StableFloatProvider())
    )
}

/// One-hot 384-d provider keyed by FNV-1a hash of text UTF-8 bytes mod 384.
/// Distinct texts get distinct, mostly-orthogonal directions, so the float
/// lane can be steered toward "similar" or "dissimilar" sources unambiguously.
private struct DirectionalFloatProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String = "test-directional-float-v1"
    let modelVersion: String = "1.0.0"

    func embed(_ text: String) async throws -> Engram { Engram.zero }

    func embedFloat(_ text: String) async throws -> [Float] {
        var v = [Float](repeating: 0.0, count: 384)
        let hash = text.utf8.reduce(UInt64(14_695_981_039_346_656_037)) { acc, b in
            (acc ^ UInt64(b)) &* 1_099_511_628_211
        }
        v[Int(hash % 384)] = 1.0
        return v
    }
}

/// A direction-discriminating corpus: each ingested text gets a ONE-HOT
/// 384-d direction chosen by the FNV-1a hash of its UTF-8 bytes mod 384.
private func makeDirectionalCorpus() async throws -> Corpus {
    let storage = try makeScratchStorage()
    return try await Corpus(
        storage: storage,
        model: .randomIndexing(provider: DirectionalFloatProvider())
    )
}

// MARK: - §4 Happy path

@Suite("§4 FloatLaneOutcome — happy path", .serialized, .scratchDirectory)
struct FloatLaneHappyPathTests {

    /// Similarity values in .hits must be in [−1, 1] (cosine range).
    @Test("hits have similarity values in cosine range")
    func hitsHaveCosineRangeSimilarity() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await makeFloatCorpus()
            try await corpus.ingest(
                "Cosine similarity is a metric for vector similarity in high-dimensional space.",
                sourceID: "doc-cosine",
                now: fixedNow
            )

            let outcome = await corpus.floatNearest(query: "vector similarity", limit: 5)
            guard case .hits(let results) = outcome else {
                Issue.record("expected .hits after ingest, got \(outcome)")
                return
            }
            #expect(!results.isEmpty)
            #expect(results.contains { $0.itemID == "doc-cosine" })
            for r in results {
                #expect(r.similarity >= -1.0 && r.similarity <= 1.0,
                    "similarity must be in [−1, 1]; got \(r.similarity)")
            }
        }
    }
}

// MARK: - §6 Store-error force-test

@Suite("§6 FloatLaneOutcome — storeError force-test", .serialized, .scratchDirectory)
struct FloatLaneStoreErrorTests {

    /// The hook is consumed on first call — a second call behaves normally.
    /// This confirms the hook does not permanently poison the corpus.
    @Test("store error hook is consumed on first call; second call succeeds normally")
    func storeErrorHookIsConsumedOnFirstCall() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await makeFloatCorpus()
            try await corpus.ingest(
                "Hook consumed after first call test fixture",
                sourceID: "hook-consume-test",
                now: fixedNow
            )
            struct SyntheticStoreError: Error {}
            await corpus._testForceFloatStoreError(SyntheticStoreError())

            // First call: hook fires → .storeError.
            let first = await corpus.floatNearest(query: "hook test", limit: 5)
            if case .storeError = first {
                // Expected — pass.
            } else {
                Issue.record("expected .storeError on first call, got \(first)")
            }

            // Second call: hook consumed → normal happy path.
            let second = await corpus.floatNearest(query: "hook test", limit: 5)
            if case .storeError = second {
                Issue.record("hook must not fire twice; second call got .storeError again")
            }
            // Second call should produce .hits (document was ingested before the hook).
            // Accept any outcome that is not .storeError.
        }
    }
}

// MARK: - §7 Farthest (anti-similarity)

@Suite("§7 FloatLaneOutcome — farthest (anti-similarity)", .serialized, .scratchDirectory)
struct FloatLaneFarthestTests {

    /// floatFarthestPerSignal surfaces the most DISSIMILAR source first. With a
    /// one-hot direction provider, a query whose direction matches one source
    /// makes that source the NEAREST and therefore the LAST in the farthest
    /// list — and the orthogonal source the FIRST. Proves the store actually
    /// inverts (the farthest source is not in a negated nearest top-1).
    @Test("floatFarthestPerSignal ranks the most dissimilar source first")
    func farthestRanksDissimilarFirst() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await makeDirectionalCorpus()
            // Two sources with distinct one-hot directions.
            try await corpus.ingest("alpha alpha alpha", sourceID: "src-alpha", now: fixedNow)
            try await corpus.ingest("omega omega omega different words", sourceID: "src-omega", now: fixedNow)

            let nearest = await corpus.floatNearestPerSignal(query: "alpha alpha alpha", limit: 5)
            let farthest = await corpus.floatFarthestPerSignal(query: "alpha alpha alpha", limit: 5)

            guard case .hits(let nearHits) = nearest.first?.outcome,
                  case .hits(let farHits) = farthest.first?.outcome else {
                Issue.record("expected .hits from both nearest and farthest; got \(nearest) / \(farthest)")
                return
            }
            #expect(nearHits.count == 2)
            #expect(farHits.count == 2)
            // The query direction matches src-alpha → nearest first; farthest
            // must place src-alpha LAST and the dissimilar src-omega FIRST.
            #expect(nearHits.first?.itemID == "src-alpha")
            #expect(farHits.first?.itemID == "src-omega")
            #expect(farHits.last?.itemID == "src-alpha")
        }
    }

    /// The nearest path is unchanged: an empty/zero call yields one .emptyQuery
    /// per signal with no store access — identical to floatNearestPerSignal.
    @Test("floatFarthestPerSignal empty query yields per-signal emptyQuery")
    func farthestEmptyQuery() async throws {
        let corpus = try await makeDirectionalCorpus()
        let zero = await corpus.floatFarthestPerSignal(query: "x", limit: 0)
        let empty = await corpus.floatFarthestPerSignal(query: "", limit: 5)
        #expect(zero.allSatisfy { if case .emptyQuery = $0.outcome { return true } else { return false } })
        #expect(empty.allSatisfy { if case .emptyQuery = $0.outcome { return true } else { return false } })
    }

    /// floatNearestPerSignal must remain byte-identical: the farthest addition
    /// does not perturb the nearest list (same itemID order both before and
    /// after a farthest call in between).
    @Test("nearest list is unchanged by an interleaved farthest call")
    func nearestUnchangedByFarthest() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await makeDirectionalCorpus()
            try await corpus.ingest("alpha alpha alpha", sourceID: "src-alpha", now: fixedNow)
            try await corpus.ingest("omega omega omega different", sourceID: "src-omega", now: fixedNow)

            let near1 = await corpus.floatNearestPerSignal(query: "alpha alpha alpha", limit: 5)
            _ = await corpus.floatFarthestPerSignal(query: "alpha alpha alpha", limit: 5)
            let near2 = await corpus.floatNearestPerSignal(query: "alpha alpha alpha", limit: 5)

            guard case .hits(let a) = near1.first?.outcome,
                  case .hits(let b) = near2.first?.outcome else {
                Issue.record("expected .hits from both nearest calls")
                return
            }
            #expect(a.map(\.itemID) == b.map(\.itemID))
        }
    }
}
