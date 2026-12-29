// RecallPoolAdmissionTests.swift
//
// The unionBest pool holds one slot per distinct candidate any lane proposed,
// bounded only by the denial-of-service ceiling `recallPoolCeiling`; a drop at
// the ceiling is deterministic and logged. The pool was once a buffer of
// `frontierK * 5 + 10` slots (330 at frontierK 64) that silently dropped every
// later proposal, so on tunnel-heavy estates the graph lane (up to 512) and
// BM25 filled it and the semantic lanes were never scored. Twin of the Rust
// tests in recall_pool/recall_pool_tests.rs; the conformance vector and log line are shared.

import Testing
import LocusKit
@testable import GeniusLocusKit

@Suite("unionBest pool admission")
struct RecallPoolAdmissionTests {

    private func ids(_ prefix: String, _ n: Int) -> [String] {
        (0..<n).map { "\(prefix)-\(String(format: "%05d", $0))" }
    }

    private func scored(_ prefix: String, _ n: Int) -> [(id: String, score: Float)] {
        (0..<n).map { (id: "\(prefix)-\(String(format: "%05d", $0))", score: 1.0 - Float($0) / (Float(n) + 1.0)) }
    }

    private func hits(_ prefix: String, _ n: Int, sources: Set<RecallEvidencePath>) -> [RecallHit] {
        scored(prefix, n).map { entry in
            RecallHit(id: entry.id, drawer: nil, sources: sources,
                      score: RecallScoreVector(locus: 0, bm25: 0, vector: 0, fieldFit: 0, coOccurrence: 0,
                                               temporal: 0, graph: 0, preference: 0, redundancyPenalty: 0,
                                               final: entry.score),
                      explanation: [])
        }
    }

    @Test("the ceiling constant equals the Rust twin's and clears every lane's maximum tenfold")
    func ceilingIsTheSharedDoSGuard() {
        #expect(GeniusLocusKit.recallPoolCeiling == 65_536)
        // frontierK ≤ 256: locus 256 + graph 512 + lexical depth 1000 +
        // Hamming 1024 + fingerprint 1024 + eight dense signals × 256.
        let widest = 256 + GeniusLocusKit.graphExpansionTotalCap + SpanRerankStage.lexicalDepth + 1024 + 1024 + 8 * 256
        #expect(GeniusLocusKit.recallPoolCeiling >= 10 * widest)
    }

    @Test("a pool larger than the old 330 slots keeps every proposal")
    func aPoolLargerThan330KeepsEveryProposal() {
        let admission = RecallPoolAdmission.admit(
            locus: ids("locus", 64), graph: ids("graph", 512),
            bm25: scored("bm25", 64), hamming: scored("hamming", 64), dense: scored("dense", 128),
            ceiling: GeniusLocusKit.recallPoolCeiling)
        #expect(admission.proposed == 832)
        #expect(admission.admittedCount == 832)
        #expect(admission.dropped.isEmpty)
        #expect(admission.logLine == nil)
        #expect(admission.admits("graph-00511") && admission.admits("dense-00127"))
    }

    @Test("the fetch's pool builder merges every proposal past 330 into the buffer")
    func thePoolBuilderHoldsEveryProposal() {
        // frontierK 64: the old buffer held 64 * 5 + 10 = 330 slots. Under a
        // question the locus lane proposes nothing; the graph lane proposes
        // 512, BM25 64, Hamming 64, dense 128, every id distinct.
        let built = GeniusLocusKit.buildRecallPool(
            locusSlice: [],
            graphHits: hits("graph", 512, sources: [.locusGraph]),
            bm25Hits: hits("bm25", 64, sources: [.corpusBM25]),
            vectorHits: hits("hamming", 64, sources: [.vectorHamming]),
            denseHits: hits("dense", 128, sources: [.vectorDense]),
            frontierK: 64, ceiling: GeniusLocusKit.recallPoolCeiling)
        #expect(built.pool.count == 768)
        #expect(built.admission.dropped.isEmpty)
        // The lanes merged last, which the old cap starved first, are present.
        let held = Set(built.pool.ids.prefix(built.pool.count))
        #expect(held.contains("hamming-00063"))
        #expect(held.contains("dense-00127"))
        if let slot = built.pool.idToIndex["dense-00127"] {
            #expect(built.pool.sourceMask[slot] & RecallCandidateBuffer.bitVectorDense != 0)
        } else {
            Issue.record("the last dense proposal must hold a slot")
        }
    }

    @Test("ids proposed by several lanes take one slot")
    func sharedIDsTakeOneSlot() {
        let shared = scored("x", 10)
        let admission = RecallPoolAdmission.admit(
            locus: ids("x", 10), graph: ids("x", 10), bm25: shared, hamming: shared, dense: shared, ceiling: 10)
        #expect(admission.proposed == 10)
        #expect(admission.dropped.isEmpty)
    }

    /// The shared conformance vector (Rust twin:
    /// recall_pool::tests::the_drop_at_the_ceiling_is_deterministic_and_logged).
    @Test("the drop at the ceiling is deterministic and logged")
    func theDropAtTheCeilingIsDeterministicAndLogged() {
        let locus = ["L1", "L0"]
        let graph = ["G0"]
        let bm25: [(id: String, score: Float)] = [("B-c", 0.5), ("B-a", 0.9), ("B-b", 0.5)]
        let hamming: [(id: String, score: Float)] = [("H-a", 0.7), ("B-a", 0.99)]
        let dense: [(id: String, score: Float)] = [("D-a", 0.3)]
        let first = RecallPoolAdmission.admit(
            locus: locus, graph: graph, bm25: bm25, hamming: hamming, dense: dense, ceiling: 5)
        #expect(first.proposed == 8)
        #expect(first.dropped == ["B-c", "H-a", "D-a"])
        for kept in ["L1", "L0", "G0", "B-a", "B-b"] { #expect(first.admits(kept)) }
        #expect(!first.admits("B-c"))
        #expect(first.logLine == "unionBest pool ceiling reached: 8 distinct proposals, ceiling 5, 3 dropped "
            + "(walk order locus, graph, bm25, hamming, dense; first dropped B-c)")
        // A different input order within the score lanes yields the same admission.
        let shuffled: [(id: String, score: Float)] = [("B-b", 0.5), ("B-c", 0.5), ("B-a", 0.9)]
        let second = RecallPoolAdmission.admit(
            locus: locus, graph: graph, bm25: shuffled, hamming: hamming, dense: dense, ceiling: 5)
        #expect(first == second)
        // The builder sizes the buffer to the admitted ids only.
        let built = GeniusLocusKit.buildRecallPool(
            locusSlice: [], graphHits: [], bm25Hits: hits("bm25", 8, sources: [.corpusBM25]),
            vectorHits: [], denseHits: [], frontierK: 64, ceiling: 5)
        #expect(built.pool.count == 5)
        #expect(built.admission.dropped == ["bm25-00005", "bm25-00006", "bm25-00007"])
    }

    @Test("at the real ceiling only the excess is dropped")
    func theRealCeilingDropsOnlyTheExcess() {
        let ceiling = GeniusLocusKit.recallPoolCeiling
        let admission = RecallPoolAdmission.admit(
            locus: [], graph: [], bm25: scored("bm25", ceiling + 100), hamming: [], dense: [], ceiling: ceiling)
        #expect(admission.proposed == ceiling + 100)
        #expect(admission.admittedCount == ceiling)
        #expect(admission.dropped.count == 100)
        #expect(admission.dropped.first == "bm25-65536")
        #expect(admission.dropped.last == "bm25-65635")
        #expect(admission.logLine != nil)
    }
}
