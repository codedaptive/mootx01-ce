import GeniusLocusKit
import Testing
@testable import NeuronKit

@Suite("Dense fused ranking")
struct DenseFusedRankingTests {
    @Test
    func denseFusedRanksLowLexicalAnswerFirst() {
        let query = NeuronKit.ReductionQuery(text: "how do you keep a boat from drifting while resting at anchor")
        // The answer's 0.99 dense score outweighs its weak lexical match; distractors score 0.5.
        let candidates = [
            candidate(id: "answer", content: "weighty iron mass dropped onto the seabed holds the vessel still", dense: 0.99, coarseRank: 0),
            candidate(id: "budget", content: "a boat club budget covered drifting buoys placed near the anchor line", dense: 0.5, coarseRank: 1),
            candidate(id: "fence", content: "a fence near the boat ramp warned of drifting silt around the anchor", dense: 0.5, coarseRank: 2),
        ]
        let fused = NeuronKit.reduce(
            composition: NeuronKit.CompositionGrid.named("dense-fused"),
            query: query, candidates: candidates, limit: 3)
        let text = NeuronKit.reduce(
            composition: NeuronKit.CompositionGrid.named("text"),
            query: query, candidates: candidates, limit: 3)
        #expect(fused.first?.id == "answer")
        #expect(text.first?.id != "answer")
    }

    private func candidate(id: String, content: String, dense: Float, coarseRank: Int) -> NeuronKit.ReductionCandidate {
        // Every column but dense is the Rust twin's RecallScoreVector::ZERO. Swift also
        // carries hammingDistance; 256 is what similarity 0 maps to (round(256 - 0 * 256)),
        // the same mapping ReductionConformanceTests uses.
        NeuronKit.ReductionCandidate(
            id: id, content: content, room: "",
            score: RecallScoreVector(
                locus: 0, bm25: 0, vector: 0, fieldFit: 0,
                coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                redundancyPenalty: 0, final: 0, hammingDistance: 256,
                dense: dense, span: .nan, cross: .nan),
            udcCode: "", udcFacets: nil, coarseRank: coarseRank,
            eventTime: nil, filedAt: nil, isCurrentlyBelieved: true)
    }
}
