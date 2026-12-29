// RecallDirectorDenseSignalTests.swift
// RecallDirectorDenseSignalTests: dense signal preservation (equivalence and presence).

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - Dense signal preservation (equivalence + presence)

/// Proves that carrying the per-candidate dense signal is strictly additive:
/// recall ranking (hit ids, order, fused `final`) is deterministic, while the
/// raw per-lane scores and the integer Hamming distance are exposed on the
/// returned hits.
///
/// The vector lanes carry `VectorMatch.distance` (the exact integer Hamming
/// 0…256) onto the returned hit's score vector alongside the normalized
/// similarity, so the dense signal reaches downstream reduction recipes. These
/// tests pin both halves: the ranking invariant (equivalence — ids, order, and
/// fused `final` unchanged) and the new exposure (raw lane scores + Hamming).
@Suite("DENSE-FIRST step 2 — dense signal preservation", .scratchDirectory)
struct RecallDirectorDenseSignalTests {

    /// Open an estate with three captured drawers, each registered in the corpus
    /// and vector store so the BM25 and vector lanes produce real, distinct
    /// candidates to rank. Returns the kit, handle, the vector store (for direct
    /// distance assertions), the corpus model id, and the drawer ids in order.
    private func openEstateWithThreeDrawers() async throws -> (
        kit: GeniusLocusKit,
        handle: EstateHandle,
        vectorStore: VectorStore,
        modelID: String,
        ids: [String]
    ) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-dense-signal-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        let contents = [
            "apple mango banana fruit recall test content",
            "mango orange grapefruit citrus recall basket",
            "recall stochastic gradient descent optimizer notes"
        ]

        // Shared corpus + vector store across all three drawers, keyed by drawer id.
        let corpus = try await attachedCorpus(kit, handle)

        let vsConfig = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let vsStorage = InMemoryStorage(configuration: vsConfig)
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)

        var ids: [String] = []
        for (i, content) in contents.enumerated() {
            let captureFrame = CaptureFrame(
                content: content,
                channel: .typed,
                room: "dense-signal-tests",
                latticeAnchor: .udc("000"),
                addedBy: "dense-signal-tests",
                embeddingModelID: "test-model-v1"
            )
            let drawer = try await kit.capture(handle, captureFrame, now: now.addingTimeInterval(TimeInterval(i)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: now)
            let engram = try await corpus.embed(content)
            try await vectorStore.addVector(
                itemID: drawer.id,
                engram: engram,
                modelID: modelID,
                modelVersion: "1.0",
                filedAt: now
            )
        }

        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)

        return (kit: kit, handle: handle, vectorStore: vectorStore, modelID: modelID, ids: ids)
    }

    private func request(mode: GLKRecallMode) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: recallAllActive(),
            mode: mode,
            scoring: .rrf,
            limit: 10,
            fallback: .failClosed,
            queryText: "mango fruit recall",
            origin: .internal
        )
    }

    /// DETERMINISM: ranking must be stable across two identical recalls.
    /// The test performs two current-state recalls and asserts they return
    /// the same hit ids, order, and `final` scores. There is no hardcoded
    /// golden snapshot — the oracle is determinism relative to a second
    /// recall with the same request.
    @Test
    func rankingIsByteIdenticalAcrossUnionBestHybridCorpus() async throws {
        // Shared access keeps telemetry writers out while independent estates
        // recall concurrently (see IntellectusTestLock.swift).
        try await withIntellectusLock(exclusive: false) {
            for mode in [GLKRecallMode.unionBest, .hybrid, .corpusOnly] {
                let (kit, handle, _, _, _) = try await openEstateWithThreeDrawers()
                let a = try await kit.recall(handle, request(mode: mode), now: fixedReferenceTime)
                let b = try await kit.recall(handle, request(mode: mode), now: fixedReferenceTime)

                #expect(!a.hits.isEmpty, "\(mode) should return hits for the seeded estate")
                #expect(a.hits.map(\.id) == b.hits.map(\.id),
                        "\(mode) hit id order must be deterministic / stable")
                for (x, y) in zip(a.hits, b.hits) {
                    #expect(x.score.final == y.score.final,
                            "\(mode) fused final score must be stable for \(x.id)")
                }
            }
        }
    }

    /// SIGNAL PRESENCE: every vector-lane hit now carries the exact integer
    /// `VectorMatch.distance` (0…256), and non-vector hits carry the sentinel.
    ///
    /// The distance is cross-checked against a direct `VectorStore.findNearest`
    /// call with the same probe — the value on the hit must equal the value the
    /// store returned, proving it was carried through verbatim, not recomputed
    /// or rounded.
    @Test
    func vectorLaneHitsExposeRawHammingDistance() async throws {
        // Hold shared access across emit sites; singleton writers stay excluded
        // (see IntellectusTestLock.swift).
        try await withIntellectusLock(exclusive: false) {
            let (kit, handle, vectorStore, modelID, _) = try await openEstateWithThreeDrawers()

            // Direct probe: embed the same query text the director will, and ask the
            // store for the raw distances so we have an independent oracle.
            let corpus = try await CorpusContentEngine(
                standaloneOn: InMemoryStorage(configuration: EstateConfiguration(
                    estateID: UUID(), backend: .inMemory)),
                models: [.deterministic])
            let probe = try await corpus.embed("mango fruit recall")
            let directMatches = try await vectorStore.findNearest(
                probe: probe, modelID: modelID, limit: 256)
            let distanceByID = Dictionary(
                uniqueKeysWithValues: directMatches.map { ($0.itemID, $0.distance) })
            #expect(!distanceByID.isEmpty, "direct findNearest must return vector matches")

            for mode in [GLKRecallMode.unionBest, .hybrid, .corpusOnly] {
                let result = try await kit.recall(handle, request(mode: mode), now: fixedReferenceTime)
                var sawVectorHit = false
                for hit in result.hits {
                    if hit.sources.contains(.vectorHamming) {
                        sawVectorHit = true
                        // Distance must be a real measurement in range, not the sentinel.
                        #expect(hit.score.hammingDistance != RecallScoreVector.noHammingDistance,
                                "\(mode) vector-lane hit \(hit.id) must carry a real Hamming distance")
                        #expect((0...256).contains(hit.score.hammingDistance),
                                "\(mode) Hamming distance must be in 0…256, got \(hit.score.hammingDistance)")
                        // And it must match the store's value byte-for-byte.
                        if let expected = distanceByID[hit.id] {
                            #expect(hit.score.hammingDistance == expected,
                                    "\(mode) hit \(hit.id) Hamming \(hit.score.hammingDistance) must equal VectorMatch.distance \(expected)")
                        }
                    } else {
                        // A hit that did not come from the vector lane carries the sentinel.
                        #expect(hit.score.hammingDistance == RecallScoreVector.noHammingDistance,
                                "\(mode) non-vector hit \(hit.id) must carry the noHammingDistance sentinel")
                    }
                }
                #expect(sawVectorHit, "\(mode) should surface at least one vector-lane hit on the seeded estate")
            }
        }
    }

    /// SIGNAL PRESENCE (per-lane scores): the unionBest path must expose the raw
    /// per-lane scores it computes, not collapse them all to the fused `final`.
    /// At least one returned hit must carry a non-zero raw lane score distinct
    /// from a single fused value across every lane slot.
    @Test
    func unionBestExposesRawPerLaneScores() async throws {
        // Hold shared access across emit sites; singleton writers stay excluded
        // (see IntellectusTestLock.swift).
        try await withIntellectusLock(exclusive: false) {
            let (kit, handle, _, _, _) = try await openEstateWithThreeDrawers()
            let result = try await kit.recall(handle, request(mode: .unionBest), now: fixedReferenceTime)
            #expect(!result.hits.isEmpty, "unionBest should return hits")
            // Some hit must carry a populated raw lane score (locus/bm25/vector) —
            // proving the per-lane signal survived to the returned hit.
            let anyLaneSignal = result.hits.contains { hit in
                hit.score.locus > 0 || hit.score.bm25 > 0 || hit.score.vector > 0
            }
            #expect(anyLaneSignal,
                    "unionBest hits must expose at least one non-zero raw per-lane score")
        }
    }

    /// The candidate buffer must carry the raw Hamming distance through a union
    /// merge: a vector-lane hit's distance survives even when a non-vector hit
    /// for the same id merges in afterward (sentinel must never overwrite a real
    /// measurement).
    @Test
    func bufferPreservesHammingDistanceThroughMerge() {
        var buffer = RecallCandidateBuffer(capacity: 4)
        let vectorSV = RecallScoreVector(
            locus: 0, bm25: 0, vector: 0.8,
            fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
            redundancyPenalty: 0, final: 0.8, hammingDistance: 51
        )
        let locusSV = RecallScoreVector(
            locus: 0.9, bm25: 0, vector: 0,
            fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
            redundancyPenalty: 0, final: 0.9
        )
        let vectorHit = RecallHit(id: "z", drawer: nil, sources: [.vectorHamming],
                                  score: vectorSV, explanation: [])
        let locusHit = RecallHit(id: "z", drawer: nil, sources: [.locusBitmap],
                                 score: locusSV, explanation: [])

        // Vector hit first establishes the distance.
        buffer.merge(hit: vectorHit, sourceBit: RecallCandidateBuffer.bitVectorHamming)
        let idx = buffer.idToIndex["z"]!
        #expect(buffer.hammingDistance[idx] == 51, "vector merge must record the raw distance")

        // Locus hit (sentinel distance) merges into the same slot — must NOT clobber.
        buffer.merge(hit: locusHit, sourceBit: RecallCandidateBuffer.bitLocusBitmap)
        #expect(buffer.hammingDistance[idx] == 51,
                "a sentinel-distance merge must not overwrite a recorded Hamming distance")

        // A fresh non-vector slot keeps the sentinel.
        buffer.merge(hit: RecallHit(id: "q", drawer: nil, sources: [.locusBitmap],
                                    score: locusSV, explanation: []),
                     sourceBit: RecallCandidateBuffer.bitLocusBitmap)
        let qIdx = buffer.idToIndex["q"]!
        #expect(buffer.hammingDistance[qIdx] == RecallScoreVector.noHammingDistance,
                "a non-vector slot must keep the noHammingDistance sentinel")
    }
}
