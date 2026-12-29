// Gate for the scope-first lexical read under an identity scope
// (GENIUSLOCUSKIT_SPEC 4.20.0, lane 2; LOCUSKIT_SPEC B-11b).
//
// One drawer that matches the query weakly; as many drawers as the lexical
// depth (lowered to 10 by the test seam) that match it strongly. Unscoped, the
// lexical top-10 holds only the strong rows. Scoped
// to the weak drawer's id, the lane must rank that row and return it, and a
// scope naming strong rows returns only those. A depth change is not served
// from the fetch cache: its key carries the lexical depth. Twin of Rust
// `id_scoped_lexical_lane.rs`.

import Testing
import Foundation
import CorpusKit
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

private let t0 = Date(timeIntervalSince1970: 1_700_000_000)

/// Zero-vector provider: the lexical lane is the signal under test.
private struct FlatProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID = "flat-v1"
    let modelVersion = "1.0.0"
    func embed(_ text: String) async throws -> Engram { Engram.zero }
    func embedFloat(_ text: String) async throws -> [Float] { [Float](repeating: 0, count: 384) }
}

private func request(_ query: String, ids: Set<String>?) -> GLKRecallRequest {
    var chain: [LocusKit.Filter] = [.unconfirmed]
    if let ids { chain.append(.idIn(ids)) }
    return GLKRecallRequest(
        frame: RecallFrame(filterChain: chain, hydrationLevel: .structured, ordering: .byEventTimeDesc),
        mode: .unionBest, scoring: .rrf, limit: 10, fallback: .failClosed,
        queryText: query, origin: .internal)
}

@Suite("Id-scoped lexical lane", .serialized)
struct IdScopedLexicalLaneTests {
    @Test("an id scope ranks the scoped drawer past the estate-wide cut")
    func idScopeRanksScopedDrawer() async throws {
        // Depth 10 and 10 strong rows: 10 >= the depth puts the weak row 11th,
        // past the unscoped cut; the scope of three needs at least 3 strong rows.
        let kit = GeniusLocusKit()
        await kit.setLexicalDepthForTests(10)
        let owner = OwnerCredentials(ownerIdentifier: "id-scope-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: t0)
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: FlatProvider())])

        func frame(_ content: String) -> CaptureFrame {
            CaptureFrame(
                content: content, channel: .typed, room: "id-scoped-lexical-tests",
                latticeAnchor: .udc("000"), addedBy: "id-scoped-lexical-tests",
                embeddingModelID: "test-model-v1", wing: "one")
        }
        let weak = try await kit.capture(handle, frame("plans quiet garden bench morning tea cousin letter"), now: t0)
        try await corpus.indexContent(id: weak.id, now: t0)
        // As many strong rows as the lexical depth (10), so the weak row
        // ranks 11th, past the cut; captured in one batch and indexed in
        // one structural batch (BM25 postings).
        let strong = try await kit.captureBatch(handle,
            Array(repeating: frame("plans travel plans travel"), count: 10), now: t0.addingTimeInterval(1))
        try await corpus.indexContentStructuralBatch(ids: strong.map(\.id), now: t0)
        try await kit.registerCorpus(corpus, for: handle)

        let query = "plans travel"
        // The lexical read itself takes the lowered depth: 11 rows match, 10 are read.
        let fetched = try await kit.planAndFetchUnionBest(
            handle, request(query, ids: nil), frontierK: 64, bm25ListCap: 64, now: Date(timeIntervalSince1970: 1_800_000_000)).fetched
        #expect(fetched.lexicalRankByID.count == 10, "\(fetched.lexicalRankByID.count)")
        let unscoped = try await kit.recall(handle, request(query, ids: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(!unscoped.hits.contains { $0.id == weak.id },
                "unscoped recall is not expected to surface the weak drawer")
        _ = try await kit.recall(handle, request(query, ids: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
        let warm = try #require(await kit.lastRecallReadCounts[handle])
        #expect(warm.lexicalReads == 0, "the same recall at the same depth is served from the fetch cache (got \(warm))")
        await kit.setLexicalDepthForTests(11)
        _ = try await kit.recall(handle, request(query, ids: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
        let deeper = try #require(await kit.lastRecallReadCounts[handle])
        #expect(deeper.lexicalReads == 1, "a recall at another lexical depth reads the lane again (got \(deeper))")
        await kit.setLexicalDepthForTests(10)
        let scoped = try await kit.recall(handle, request(query, ids: [weak.id]), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(scoped.hits.count == 1, "the scope holds exactly one drawer")
        #expect(scoped.hits.first?.id == weak.id, "the scoped drawer must be found under its id scope")
        let three: Set<String> = Set(strong.prefix(3).map(\.id))
        let scopedStrong = try await kit.recall(handle, request(query, ids: three), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(Set(scopedStrong.hits.map(\.id)) == three, "only the scoped strong rows return")
        #expect(!scopedStrong.hits.contains { $0.id == weak.id })
    }
}
