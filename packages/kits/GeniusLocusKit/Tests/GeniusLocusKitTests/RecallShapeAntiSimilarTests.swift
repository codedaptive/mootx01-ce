// RecallShapeAntiSimilarTests.swift
//
// Tests for 6b-modifiers-antisim: RecallShape.antiSimilarLanes wired into the
// unionBest dense lane. Anti-similarity (FARTHEST objective) is the "find things
// UNLIKE this" capability — it changes WHICH candidates the dense store returns
// (the most dissimilar), then forwards them into the same RRF/consensus fold.
//
// Observable design — dense PROVENANCE under frontierK truncation:
//   The dense lane retrieves only its top `frontierK` sources (≥ 64). With a
//   corpus LARGER than frontierK, the nearest pass keeps the most-similar
//   sources and DROPS the most-dissimilar tail; the farthest pass keeps the
//   most-dissimilar sources and drops the most-similar head. A drawer in the
//   dropped tail therefore carries `vectorDense:<modelID>` provenance ONLY when
//   its lane is anti-similar (farthest) — a clean, fixture-robust signal that a
//   reweighting (which never changes WHICH sources are retrieved) cannot produce.
//
//   • test (a)  — an anti-similar lane surfaces the most-dissimilar drawer
//                 (dense provenance present under anti-similar, absent under
//                 nearest).
//   • test (b)  — DISTINCTNESS: anti-similar+positive (the dissimilar drawer
//                 GAINS dense provenance) vs nearest+negative weight (it does
//                 NOT — never retrieved). The two are different mechanisms.
//   • test (c)  — anti-similar composes with a signed weight: same farthest
//                 retrieval, w>0 vs w<0 both target the dissimilar drawer.
//   • test (d)  — back-compat: nil vs empty antiSimilarLanes is byte-identical.
//
// The inference closure gives each drawer a distinct one-hot direction so the
// nearest/farthest ordering is deterministic and reproduces across Swift/Rust.

// the whole-record float lane is always active.
import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitWholeRecordDense
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("RecallShape.antiSimilarLanes — farthest objective in unionBest (6b-modifiers-antisim)", .serialized)
struct RecallShapeAntiSimilarTests {

    private static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    static let miniLMID = "minilm-v6"

    /// Number of drawers — must exceed the dense frontierK (pinned to the 64
    /// floor below) so the nearest and farthest passes keep DIFFERENT top-K
    /// source sets and the dense lane drops a most-dissimilar tail.
    static let drawerCount = 80

    /// The dense candidate-pool depth, PINNED to the engine floor (64) via the
    /// RecallShape `frontierK` override so it is independent of the request
    /// `limit`. With `drawerCount` (80) > 64 the dense lane must drop 16 sources;
    /// nearest drops the most-dissimilar tail, farthest drops the most-similar
    /// head. The request `limit` stays large so the dropped drawers still appear
    /// in the RESULT (via the locus lane) — only their DENSE provenance differs.
    private static let pinnedFrontierK = 64

    /// A `.rrf`-scored unionBest recall frame. Every request pins `frontierK` to
    /// the floor (64) so the dense top-K truncation is observable. `extra`
    /// supplies any per-test lane weights / anti-similar lanes; `frontierK` is
    /// always merged in. A nil `extra` still yields a shape (frontierK only),
    /// which the back-compat test treats as the neutral baseline.
    func unionBestRRF(
        query: String,
        laneWeights: [String: Float] = [:],
        antiSimilarLanes: Set<String> = [],
        limit: Int = drawerCount
    ) -> GLKRecallRequest {
        let shape = RecallShape(
            laneWeights: laneWeights,
            antiSimilarLanes: antiSimilarLanes,
            frontierK: Self.pinnedFrontierK
        )
        return GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ),
            mode: .unionBest,
            scoring: .rrf,
            limit: limit,
            fallback: .failClosed,
            queryText: query,
            origin: .internal,
            recallShape: shape
        )
    }

    /// Open a SINGLE-provider estate with `drawerCount` drawers. Drawer i is
    /// captured with i + 2 words, so its float direction sits at a distinct
    /// angle from the one-word `query`; cosine ordering is deterministic and the
    /// dense top-K truncation drops a well-defined tail.
    ///
    /// Returns the kit, handle, the captured drawer ids (index-aligned), and the
    /// query string aligned to drawer 0.
    func openLargeEstate(owner ownerID: String)
        async throws -> (kit: GeniusLocusKit, handle: EstateHandle, ids: [String], query: String) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)

        // MONOTONIC cosine spread: a drawer's direction is [cos θ, sin θ, 0…] with
        // θ proportional to its WORD count (WordCountAngleProvider). The query has
        // the fewest words (θ≈0), so cosine-to-query decreases monotonically as a
        // drawer's word count grows — drawer i (i filler words) is the i-th most
        // dissimilar. This makes "most dissimilar" UNAMBIGUOUS (no cosine ties),
        // so the dense top-K truncation drops a well-defined tail and the farthest
        // pass keeps a well-defined head. The query's own count is pinned smallest
        // below. The provider is registered under `miniLMID` so the dense lane
        // key the tests steer is its own.
        let corpus = try await attachedCorpus(
            kit, handle, models: [.lsa(provider: WordCountAngleProvider(modelID: Self.miniLMID))])
        let vsStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let hammingModelID = await corpus.modelID

        // Drawer i has a distinct WORD count (i + 2 words) so its direction angle
        // θ(i) is monotonic in i; drawer 0 (fewest words) is closest to the query.
        // Each drawer also carries a unique lead word so BM25/Hamming still treat
        // them as distinct documents.
        var ids: [String] = []
        for i in 0..<Self.drawerCount {
            let filler = Array(repeating: "word", count: i + 1).joined(separator: " ")
            let content = "doc\(i) \(filler)"
            let frame = CaptureFrame(
                content: content,
                channel: .typed,
                room: "recall-shape-antisim-tests",
                latticeAnchor: .udc("000"),
                addedBy: "recall-shape-antisim-tests",
                embeddingModelID: "test-model-v1"
            )
            let drawer = try await kit.capture(handle, frame, now: Self.t0.addingTimeInterval(TimeInterval(i)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            let engram = try await corpus.embed(content)
            try await vectorStore.addVector(
                itemID: drawer.id, engram: engram, modelID: hammingModelID,
                modelVersion: "1.0", filedAt: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)
        // Query: a single token → θ≈0 → closest to the low-index drawers, farthest
        // from the high-index drawers (the most-dissimilar tail the dense top-K
        // truncates under nearest).
        let query = "queryword"
        return (kit: kit, handle: handle, ids: ids, query: query)
    }

    /// Whether the dense lane voted for `id` (the `vectorDense:<miniLMID>`
    /// provenance token is present on that hit's explanation).
    func hasDenseProvenance(_ id: String, in result: GLKRecallResult) -> Bool {
        (result.hits.first { $0.id == id }?.explanation ?? [])
            .joined(separator: " | ")
            .contains("vectorDense:\(Self.miniLMID)")
    }

    /// Find a drawer that the dense lane drops under NEAREST (no dense provenance)
    /// but is present in the corpus — i.e. a most-dissimilar tail drawer. Returns
    /// its id, or nil if the truncation did not drop any provenance (corpus too
    /// small — a test setup error).
    func someNearestDroppedDrawer(_ result: GLKRecallResult, ids: [String]) -> String? {
        // Scan from the most-dissimilar end (high indices) for a drawer present in
        // the result but WITHOUT dense provenance under nearest.
        for id in ids.reversed() where result.hits.contains(where: { $0.id == id }) {
            if !hasDenseProvenance(id, in: result) { return id }
        }
        return nil
    }
}
