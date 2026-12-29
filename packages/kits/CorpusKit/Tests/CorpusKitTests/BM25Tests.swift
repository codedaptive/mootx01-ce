import Testing
import Foundation
import SubstrateTypes
@testable import CorpusKit
import CorpusKitProviders
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// SimHash, Hamming, OR-reduce, HammingNN top-K, HLC, AuditGate, NMF, FFT
// and every other substrate primitive live in SubstrateTypes,
// SubstrateKernel and SubstrateML. Swift and Rust implementations are
// byte-identical, gated by conformance vectors
// (docs/engineering/HARNESS_REFERENCE.md).
// ─────────────────────────────────────────────────────────────────

@Suite("BM25Index")
struct BM25Tests {

    func makeIndex() -> BM25Index {
        BM25Index(tokenizer: DeterministicTokenizer())
    }

    func makeChunk(_ text: String, _ id: UUID = UUID()) -> Chunk {
        Chunk(
            id: id,
            sourceID: "doc",
            startOffset: 0,
            length: text.count,
            text: text,
            hlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1)
        )
    }

    /// Tokenise a query with the same tokenizer the test index uses.
    func tokens(_ query: String) -> [String] {
        DeterministicTokenizer().keywordTokens(query)
    }

    @Test func emptyIndexReturnsEmpty() async {
        let idx = makeIndex()
        let results = await idx.topK(10, for: tokens("anything"))
        #expect(results.isEmpty)
    }

    @Test func findsTermInIndexedChunk() async {
        let idx = makeIndex()
        let c1 = makeChunk("the quick brown fox jumps over the lazy dog")
        let c2 = makeChunk("a completely unrelated sentence about cats")
        await idx.index([c1, c2])
        let hits = await idx.topK(5, for: tokens("fox"))
        #expect(!hits.isEmpty)
        #expect(hits.first?.id == c1.id, "fox-bearing chunk should rank first")
    }

    @Test func higherTFRanksHigher() async {
        let idx = makeIndex()
        let c1 = makeChunk("cat cat cat cat cat")
        let c2 = makeChunk("cat and one other thing")
        await idx.index([c1, c2])
        let hits = await idx.topK(5, for: tokens("cat"))
        #expect(hits.first?.id == c1.id, "higher TF should rank first")
    }

    /// SPEC B-2; twin: bm25_tests.rs search_with_limit.
    @Test func searchWithLimit() async {
        let idx = makeIndex()
        await idx.index((0..<5).map { makeChunk("keyword document \($0)") })
        let hits = await idx.topK(2, for: tokens("keyword"))
        #expect(hits.count == 2)
    }

    @Test func removeCleansPostings() async {
        let idx = makeIndex()
        let c = makeChunk("ephemeral document content")
        await idx.index([c])
        let count1 = await idx.documentCount()
        #expect(count1 == 1)
        await idx.remove(c.id)
        let count2 = await idx.documentCount()
        #expect(count2 == 0)
        let hits = await idx.topK(5, for: tokens("ephemeral"))
        #expect(hits.isEmpty)
    }
}
