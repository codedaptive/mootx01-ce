// RecallShapeSignedWeightTests.swift
//
// Tests for the 6b-modifiers-core RecallShape signed-weight fusion ENGINE.
//
// RecallShape makes the RecallDirector's RRF fusion STEERABLE by signed per-lane
// weights, without changing the fusion algorithm. These tests prove, on the
// hybrid lane (locus + bm25 + hamming, all routed through the Ranker's weighted rrf fuseN):
//
//   (a) nil-shape back-compat — an absent shape is BYTE-IDENTICAL to today.
//   (b) exclusion — a lane weighted 0 drops that lane's votes entirely.
//   (c) suppression — a lane weighted < 0 DEMOTES a candidate it ranks high.
//   (d) leave-one-out — nulling one signal removes that signal's contribution.
//   (e) frontierK override — the shape can widen/narrow the pool, clamped.
//
// Exclusion (weight 0) and suppression (weight < 0) are DISTINCT behaviours and
// are tested separately. Anti-similarity (true farthest-K retrieval) is a
// separate concern decomposed to 6b-modifiers-antisim and is NOT exercised here.

import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("RecallShape signed-weight fusion engine (6b-modifiers)", .serialized)
struct RecallShapeSignedWeightTests {

    private static let now = Date(timeIntervalSinceReferenceDate: 1_000_000)

    /// Open an estate with three captured drawers, registered in a deterministic
    /// corpus + vector store so the BM25 and Hamming lanes produce real, distinct
    /// candidates. Mirrors RecallDirectorTests.openEstateWithThreeDrawers.
    func openEstateWithDrawers(_ contents: [String], owner ownerID: String)
        async throws -> (kit: GeniusLocusKit, handle: EstateHandle, ids: [String]) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.now)

        let corpus = try await attachedCorpus(kit, handle)
        let vsStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID

        var ids: [String] = []
        for content in contents {
            let frame = CaptureFrame(
                content: content,
                channel: .typed,
                room: "recall-shape-tests",
                latticeAnchor: .udc("000"),
                addedBy: "recall-shape-tests",
                embeddingModelID: "test-model-v1"
            )
            let drawer = try await kit.capture(handle, frame, now: Self.now.addingTimeInterval(TimeInterval(ids.count)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: Self.now)
            let engram = try await corpus.embed(content)
            try await vectorStore.addVector(
                itemID: drawer.id, engram: engram, modelID: modelID,
                modelVersion: "1.0", filedAt: Self.now)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)
        return (kit: kit, handle: handle, ids: ids)
    }

    /// A hybrid `.rrf` request — the lane that routes locus/bm25/hamming through
    /// the Ranker's weighted `rrf` fusion — optionally carrying a shape.
    func hybridRequest(query: String, shape: RecallShape? = nil) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: recallAllActive(),
            mode: .hybrid,
            scoring: .rrf,
            limit: 10,
            fallback: .failClosed,
            queryText: query,
            origin: .internal,
            recallShape: shape
        )
    }

    let contents = [
        "apple mango banana fruit recall test content",
        "mango orange grapefruit citrus recall basket",
        "recall stochastic gradient descent optimizer notes"
    ]
}
