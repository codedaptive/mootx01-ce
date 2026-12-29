// Gate for the scope-first lexical read (GENIUSLOCUSKIT_SPEC 4.17.0, lane 2).
//
// One drawer in wing "alpha" that matches the query weakly; as many drawers
// in wing "beta" as the lexical depth (lowered to 50 by the test seam) that
// match it strongly. Unscoped, the lexical top-50 holds only beta rows.
// Scoped to alpha, the lane must rank alpha's own row and return it. A depth
// change is not served from the fetch cache: its key carries the lexical
// depth. Twin of Rust `wing_scoped_lexical_lane.rs`.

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

private func request(_ query: String, wing: String?) -> GLKRecallRequest {
    var chain: [LocusKit.Filter] = [.unconfirmed]
    if let wing { chain.append(.inWing(wing)) }
    return GLKRecallRequest(
        frame: RecallFrame(filterChain: chain, hydrationLevel: .structured, ordering: .byEventTimeDesc),
        mode: .unionBest, scoring: .rrf, limit: 10, fallback: .failClosed,
        queryText: query, origin: .internal)
}

@Suite("Wing-scoped lexical lane", .serialized)
struct WingScopedLexicalLaneTests {
    @Test("a wing scope ranks the wing's own drawer past the estate-wide cut")
    func wingScopeRanksOwnDrawer() async throws {
        // Depth 50 and 50 beta rows: 50 >= the depth puts alpha 51st, past the
        // unscoped cut; 50 <= the depth keeps every beta row in the scoped read,
        // so all 50 tie; 50 > 4N = 40 (limit 10, RecallDirector's 4N tie
        // window) keeps the tie open past 4N.
        let kit = GeniusLocusKit()
        await kit.setLexicalDepthForTests(50)
        let owner = OwnerCredentials(ownerIdentifier: "wing-scope-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: t0)
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: FlatProvider())])

        func frame(_ content: String, wing: String) -> CaptureFrame {
            CaptureFrame(
                content: content, channel: .typed, room: "wing-scoped-lexical-tests",
                latticeAnchor: .udc("000"), addedBy: "wing-scoped-lexical-tests",
                embeddingModelID: "test-model-v1", wing: wing)
        }
        // The wanted drawer: one query term, many other words (weak BM25).
        let alpha = try await kit.capture(handle,
            frame("plans quiet garden bench morning tea cousin letter", wing: "alpha"), now: t0)
        try await corpus.indexContent(id: alpha.id, now: t0)
        // 50 stronger matches in another wing, as many as the lexical depth,
        // so alpha's row ranks 51st, past the cut: both query terms, nothing
        // else. Captured in one batch and indexed in one structural batch
        // (BM25 postings).
        let betaRows = try await kit.captureBatch(handle,
            Array(repeating: frame("plans travel plans travel", wing: "beta"), count: 50), now: t0.addingTimeInterval(1))
        try await corpus.indexContentStructuralBatch(ids: betaRows.map(\.id), now: t0)
        try await kit.registerCorpus(corpus, for: handle)

        let query = "plans travel"
        // The lexical read itself takes the lowered depth: 51 rows match, 50 are read.
        let fetched = try await kit.planAndFetchUnionBest(
            handle, request(query, wing: nil), frontierK: 64, bm25ListCap: 64, now: Date(timeIntervalSince1970: 1_800_000_000)).fetched
        #expect(fetched.lexicalRankByID.count == 50, "\(fetched.lexicalRankByID.count)")
        let unscoped = try await kit.recall(handle, request(query, wing: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(!unscoped.hits.contains { $0.id == alpha.id },
                "unscoped recall is not expected to surface the weak alpha drawer")
        _ = try await kit.recall(handle, request(query, wing: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
        let warm = try #require(await kit.lastRecallReadCounts[handle])
        #expect(warm.lexicalReads == 0, "the same recall at the same depth is served from the fetch cache (got \(warm))")
        await kit.setLexicalDepthForTests(51)
        _ = try await kit.recall(handle, request(query, wing: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
        let deeper = try #require(await kit.lastRecallReadCounts[handle])
        #expect(deeper.lexicalReads == 1, "a recall at another lexical depth reads the lane again (got \(deeper))")
        await kit.setLexicalDepthForTests(50)
        let scoped = try await kit.recall(handle, request(query, wing: "alpha"), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(scoped.hits.count == 1, "the alpha wing holds exactly one drawer")
        #expect(scoped.hits.first?.id == alpha.id, "the wing's own drawer must be found under scope")
        let beta = try await kit.recall(handle, request(query, wing: "beta"), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(beta.hits.isEmpty, "\(beta.hits.map(\.id))")
        #expect(beta.degradedStages.contains("tie.nonDeterminate"), "\(beta.degradedStages)")
        #expect(!beta.hits.contains { $0.id == alpha.id })
    }
}
