// RecallShapeUnionBestTests.swift
//
// Tests for 6b-modifiers-core-2: RecallShape steering wired into the unionBest
// lane — the ONLY lane where the per-signal DENSE float signals actually fuse.
//
// RecallShape steers the corpusOnly and hybrid RRF lanes; this suite (its cases in
// RecallShapeUnionBestTests+Steering.swift) proves the
// dense `dense:<modelID>` weights also steer the dense signals in unionBest, and
// that the fixed lanes (locus/bm25/hamming/dense) are shape-steerable in the
// unionBest weighted-column score too. A multi-provider corpus
// (`init(models:)`) gives two distinct dense signals (minilm-v6, mpnet-base-v2):
//
//   (a) exclusion of one dense signal (`dense:<modelID>`=0) removes exactly that
//       signal's votes from the consensus.
//   (b) suppression of a dense signal (`<0`) demotes a drawer it ranks high.
//   (c) leave-one-out determinism — nulling one dense signal twice is identical.
//   (d) a fixed-lane exclusion (`bm25`=0) zeroes bm25's column in unionBest.
//   (e) nil-shape == all-ones-shape is byte-identical in unionBest (back-compat).
//
// The inference closures mirror DenseLanePerSignalFusionTests: distinct first
// tokens drive distinct embeddings so the per-signal cosine ordering is
// deterministic and reproducible across the Swift/Rust ports.

// Whole-record float lane tests.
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

@Suite("RecallShape dense steering in the unionBest lane (6b-modifiers-core-2)", .serialized)
struct RecallShapeUnionBestTests {

    private static let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    /// modelID constants for the two held providers (CorpusKit canonical ids).
    static let miniLMID = "minilm-v6"
    static let mpNetID  = "mpnet-base-v2"

    /// A `.rrf`-scored unionBest recall frame matching every active row,
    /// optionally carrying a `RecallShape`.
    func unionBestRRF(query: String, shape: RecallShape? = nil, limit: Int = 10)
        -> GLKRecallRequest {
        GLKRecallRequest(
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

    /// Open an estate with `contents` captured, registered against a TWO-provider
    /// corpus (miniLM + mpnet) and a Hamming vector store so the dense float lane
    /// fans out across both held signals AND the bm25/hamming lanes also vote.
    ///
    /// miniLM ranks BOTH docs (a shared component pulls everything toward the
    /// query); mpnet aligns ONLY the consensus doc (axis 1) with the query and
    /// routes other lead tokens to a distant axis — so a doc surfaced only by
    /// mpnet is the lever for the exclusion/suppression assertions.
    func openTwoProviderEstate(_ contents: [String], owner ownerID: String)
        async throws -> (kit: GeniusLocusKit, handle: EstateHandle, ids: [String]) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)

        // The two slots are registered under `miniLMID` / `mpNetID` so the
        // `dense:<modelID>` keys the shapes steer name these providers.
        let corpus = try await attachedCorpus(
            kit, handle,
            models: [
                .lsa(provider: FirstWordAxisProvider(modelID: Self.miniLMID)),
                .lsa(provider: TwoAxisProvider(modelID: Self.mpNetID)),
            ]
        )
        // Hamming vector store so the bm25 + hamming fixed lanes also produce hits.
        let vsStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let hammingModelID = await corpus.modelID

        var ids: [String] = []
        for content in contents {
            let frame = CaptureFrame(
                content: content,
                channel: .typed,
                room: "recall-shape-unionbest-tests",
                latticeAnchor: .udc("000"),
                addedBy: "recall-shape-unionbest-tests",
                embeddingModelID: "test-model-v1"
            )
            let drawer = try await kit.capture(handle, frame, now: Self.t0.addingTimeInterval(TimeInterval(ids.count)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            let engram = try await corpus.embed(content)
            try await vectorStore.addVector(
                itemID: drawer.id, engram: engram, modelID: hammingModelID,
                modelVersion: "1.0", filedAt: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)
        return (kit: kit, handle: handle, ids: ids)
    }

    // Two docs: one ranked by BOTH dense signals (consensus), one ranked ONLY by
    // mpnet (single). Captured single-first so byEventTimeDesc + dense agree.
    let singleContent = "zeta unrelated divergent wording only one signal aligns here"
    let consensusContent = "alpha consensus topic shared across both embedding signals"
    let query = "alpha consensus topic shared across both embedding signals"
}
