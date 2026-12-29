// UnionBestMMRShingleOnceTests.swift
//
// Pins the unionBest MMR selection order for a full-hydration recall over a
// pool whose top three candidates by relevance are near-duplicates.
//
// Step 10 of `RecallDirector.recallUnionBest` compares each selected
// candidate against every remaining candidate. The similarity term is the
// SubstrateML character-3-gram shingle Jaccard over the bodies hydrated at
// step 9.5; each body is shingled ONCE and the sets are reused across both
// MMR phases. The pinned order below was produced by the current build under
// the default lane budget (the whole-record vector column out of the fused
// score). The set overload computes the same |∩|/|∪| as the string overload,
// so the selection must not move.
//
// Tests:
//   1. fullHydrationNearDuplicateOrderIsPinned — the matrixAware order
//      matches the pinned order and is stable across two recalls.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("UnionBest MMR shingles each candidate once", .serialized)
struct UnionBestMMRShingleOnceTests {

    /// Three near-duplicate bodies at the top of the relevance order (bodies
    /// 0 to 2: the query itself plus one trailing word, one shared 3-gram
    /// cluster) and six diverse bodies that carry the query terms in longer,
    /// different phrasing. The pool (9) is larger than the 2N working view
    /// (4 at `limit: 2`), so step 10 decides which candidates enter the view
    /// and in which order; see `pinnedOrder` for what the pin gates.
    static let bodies: [String] = [
        "quarterly budget review meeting notes finance team",
        "quarterly budget review meeting notes finance team ok",
        "quarterly budget review meeting notes finance team yes",
        "finance team quarterly review: budget meeting notes and action items about vendor contracts",
        "meeting notes, finance team: quarterly budget review of travel policy and expense caps",
        "notes from the finance team budget review meeting each quarterly cycle for headcount plans",
        "quarterly finance team notes: budget review meeting covering software licences",
        "budget review meeting notes with the finance team about the quarterly forecast model",
        "team meeting notes quarterly budget review by finance on the new office lease",
    ]

    static let query = "quarterly budget review meeting notes finance team"

    /// Pinned order (by body text) for `limit: 2` at `hydrationLevel: .full`,
    /// `.matrixAware` scoring. Only matrixAware is pinned: under `.rrf` every
    /// candidate ties at the presentation cut, the 4N widening exhausts the
    /// pool, and the whole tie group is returned, so the MMR term cannot move
    /// membership there.
    ///
    /// The order is produced under the default lane budget, which since the
    /// Encoder Rerank Program leaves the whole-record vector column out of the
    /// fused score (`RecallShape.defaultWeight`: `signal:vector` = 0). On this
    /// fixture that budget scores every body by bm25 alone (the locus column
    /// is out of text-query scoring since COL-1; the cold columns are absent),
    /// so the two trailing-word near-duplicates (bodies 1 and 2: identical
    /// term frequencies, identical token length) tie exactly, and their bm25
    /// lead over the diverse bodies exceeds the ρ-scaled shingle penalty for
    /// the later view slots. The tie straddles the presentation cut at
    /// limit 2, phase 2 widens to 4N, and ruling 1 returns the tie group
    /// whole: three hits for a two-hit request. With the vector column in the
    /// fused score (`signal:vector` = 1.0) the same recall returns
    /// [body 0, body 6]: the vector column broke the near-duplicate tie and
    /// lifted body 6 ("quarterly finance team notes: budget review meeting
    /// covering software licences") into the second slot. That was the pin
    /// until the default changed; the near-duplicate admission is the vector
    /// tie-break going away, not the MMR losing its penalty.
    ///
    /// What the pin still gates: the MMR picks the near-duplicates in
    /// shingle-penalty order (body 2, "... yes", shares fewer 3-grams with
    /// body 0 than body 1, "... ok", so it is selected first) and the
    /// presentation sort, stable in both ports, keeps that order inside the
    /// tie group. Mutation control: a build with the similarity term zeroed
    /// returns [body 0, body 1, body 2], the relevance-only selection order.
    /// That gate is the mutual order of an exact (score, subject) tie, which
    /// ruling 3 leaves unspecified by design; the admission gate proper is the
    /// cross-port fixture (UnionBestMMRCrossPortFixtureTests), where the
    /// near-duplicates stay out under the default budget.
    static let pinnedOrder: [GLKRecallScoring: [String]] = [
        .matrixAware: [
            "quarterly budget review meeting notes finance team",
            "quarterly budget review meeting notes finance team yes",
        ],
    ]

    /// Open an in-memory estate with every fixture body captured, indexed
    /// in an attached corpus, and registered in a shared vector store keyed by
    /// drawer id, so the locus, BM25, and Hamming lanes all supply candidates.
    private func openFixtureEstate() async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-mmr-shingle-once")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        let corpus = try await attachedCorpus(kit, handle)
        let vsStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)

        for (i, body) in Self.bodies.enumerated() {
            let frame = CaptureFrame(
                content: body,
                channel: .typed,
                room: "mmr-shingle-once",
                latticeAnchor: .udc("000"),
                addedBy: "mmr-shingle-once",
                embeddingModelID: "test-model-v1"
            )
            let drawer = try await kit.capture(handle, frame, now: now.addingTimeInterval(TimeInterval(i)))
            // Clear the facts capture wrote: BM25 reads them, the two ports derive
            // different facts, and the Rust twin shares this pinned order, so both
            // ports index the body alone.
            try await kit.setSSCFacts(in: handle, nil, for: drawer.id, now: now)
            try await corpus.indexContent(id: drawer.id, now: now)
            let engram = try await corpus.embed(body)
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
        return (kit, handle)
    }

    private func request(scoring: GLKRecallScoring) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .full,
                ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: scoring,
            limit: 2,
            fallback: .failClosed,
            queryText: Self.query,
            origin: .internal
        )
    }

    // MARK: - 1. Pinned order

    @Test("full-hydration unionBest order over near-duplicates matches the pinned order")
    func fullHydrationNearDuplicateOrderIsPinned() async throws {
        // Shared access excludes telemetry writers without serialising other
        // emit-only tests (see IntellectusTestLock.swift).
        try await withIntellectusLock(exclusive: false) {
            for (scoring, expected) in Self.pinnedOrder.sorted(by: { $0.key.rawValue < $1.key.rawValue }) {
                let (kit, handle) = try await openFixtureEstate()
                let first = try await kit.recall(handle, request(scoring: scoring), now: Date(timeIntervalSinceReferenceDate: 1_000_100))
                let second = try await kit.recall(handle, request(scoring: scoring), now: Date(timeIntervalSinceReferenceDate: 1_000_100))
                let observed = first.hits.map { $0.drawer?.content ?? "" }
                #expect(!first.degradedStages.contains("pool.hydrateBodies.mmr"),
                        "\(scoring) step 9.5 hydration must succeed so step 10 runs on shingle sets")
                #expect(observed.allSatisfy { !$0.isEmpty },
                        "\(scoring) .full recall must return bodies; got \(observed)")
                #expect(observed == expected,
                        "\(scoring) order moved. observed: \(observed)")
                #expect(first.hits.map(\.id) == second.hits.map(\.id),
                        "\(scoring) order must be stable across two identical recalls")
                // No `kit.close(handle)`: the same convention as the other
                // corpus-plus-vector-store recall tests in this target. Closing
                // this kit while the drain-stage suites run in parallel stalled
                // their encode drains (`drainTimeout(pending: 0, inFlight: 1)`
                // in three tests, reproduced three times with the close and
                // absent without this file); the in-memory estate is released
                // with the kit.
            }
        }
    }

}
