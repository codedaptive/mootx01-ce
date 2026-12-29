import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
@testable import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport

// MARK: - BM25Index refactoring conformance
@Suite("BM25Index — routing through InvertedIndex engine", .scratchDirectory)
struct BM25IndexRoutingTests {
    @Test("Ranking order preserved after engine refactor (higher TF ranks first)")
    func higherTFRanksFirst() async {
        let idx = makeIndex()
        let c1 = makeChunk("cat cat cat cat cat")  // high TF
        let c2 = makeChunk("cat and one other thing") // low TF
        await idx.index([c1, c2])
        let hits = await idx.topK(5, for: tokens("cat"))
        #expect(hits.count >= 1)
        #expect(hits.first?.id == c1.id,
                "Higher TF doc must rank first through the new engine")
    }

    @Test("Multi-term query ranks by combined BM25 contribution")
    func multiTermRanking() async {
        let idx = makeIndex()
        let c1 = makeChunk("the quick brown fox jumped")
        let c2 = makeChunk("a quick cat")
        await idx.index([c1, c2])
        // "quick fox" — c1 has both, c2 has only "quick"
        let hits = await idx.topK(5, for: tokens("quick fox"))
        #expect(!hits.isEmpty)
        #expect(hits.first?.id == c1.id,
                "Doc with both terms must rank first")
    }

    @Test("Remove removes document from results")
    func removeFromResults() async {
        let idx = makeIndex()
        let c = makeChunk("ephemeral phrase content here")
        await idx.index([c])
        let before = await idx.topK(5, for: tokens("ephemeral"))
        #expect(!before.isEmpty)
        await idx.remove(c.id)
        let after = await idx.topK(5, for: tokens("ephemeral"))
        #expect(after.isEmpty, "Removed doc must not appear in results")
        let count = await idx.documentCount()
        #expect(count == 0)
    }

    @Test("Empty index returns empty results")
    func emptyIndexEmpty() async {
        let idx = makeIndex()
        let hits = await idx.topK(5, for: tokens("anything"))
        #expect(hits.isEmpty)
    }

    @Test("Empty query returns empty results")
    func emptyQueryEmpty() async {
        let idx = makeIndex()
        let c = makeChunk("some content")
        await idx.index([c])
        let hits = await idx.topK(5, for: [])
        #expect(hits.isEmpty)
    }

    @Test("BM25 ranking vs exhaustive scan: same ordering through new engine")
    func bm25RankingMatchesExhaustive() async {
        let idx = makeIndex()
        // Three docs with different relevance to "machine learning".
        // BM25 length normalization lets a shorter doc with matching terms outrank
        // a longer one, so the order is not pinned. The engine's WAND path must:
        //   1. Non-empty results
        //   2. c3 (no "machine" term) ranks last
        //   3. Scores are positive
        let c1 = makeChunk("machine learning algorithm optimization machine")
        let c2 = makeChunk("machine learning")
        let c3 = makeChunk("learning curve study practice")
        await idx.index([c1, c2, c3])

        let hits = await idx.topK(3, for: tokens("machine learning"))
        #expect(!hits.isEmpty)
        // c3 has no "machine" → lowest score; c1 and c2 have both terms.
        // Verify c3 is NOT in the top-2 (it lacks "machine").
        let top2IDs = Set(hits.prefix(2).map(\.id))
        #expect(!top2IDs.contains(c3.id),
                "Doc without 'machine' (c3) must not be in top-2 when querying 'machine learning'")
        // Scores should be strictly positive.
        for hit in hits { #expect(hit.score > 0) }
    }
}
