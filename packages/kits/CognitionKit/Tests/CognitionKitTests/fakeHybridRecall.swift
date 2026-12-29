// fakeHybridRecall.swift
//
// A fake of NeuronKit `hybridRecall` over fixed rows, for a recipe's
// `hybridRecallHook`.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit

/// NeuronKit `hybridRecall` over an estate holding `rows` with `scoring`'s
/// providers, for a recipe's `hybridRecallHook`. The frame lane is
/// `fakeFrameRecall`; the scored lane, when the recipe sends one, keeps only
/// evidence-bearing hits, so it is the BM25-then-Hamming hits under `.indexed`
/// and empty under `.degraded`. Then hybridRecall's own steps run: scored hits
/// lead the union and frame rows follow, deduplicated; with cue terms and no
/// scored hit the fusion is lexical-dominant (1.0 / 0.0); the union is
/// reranked by NeuronKit's `HybridRecallEngine.rerank` and paged by the
/// tuning's page size. The estate holds no provisioned tuning or diversity
/// preference, so the caller's tuning applies as given.
func fakeHybridRecall(_ rows: [Drawer], scoring: FakeScoring = .degraded) -> RecipeHooks.HybridRecall {
    { frame, _, _, _, tuning, cueTerms, scoredLane in
        var lead: [Drawer] = []
        if let scoredLane, scoring == .indexed {
            let hits = fakeScoredRows(rows, scoredLane.frame, query: scoredLane.queryText, scoring: scoring)
            lead = fakeHydrated(scoredLane.frame.limit.map { Array(hits.prefix($0)) } ?? hits,
                                scoredLane.frame.hydrationLevel)
        }
        var seen = Set(lead.map(\.id))
        let union = lead + fakeFrameRecall(rows, frame).filter { seen.insert($0.id).inserted }
        let effective = !cueTerms.isEmpty && lead.isEmpty
            ? RecallFrameTuning(bm25Weight: 1.0, vectorWeight: 0.0, rrfK: tuning.rrfK,
                                mmrLambda: tuning.mmrLambda, pageSize: tuning.pageSize)
            : tuning
        return makeRecallStream(
            rows: HybridRecallEngine.rerank(drawers: union, tuning: effective, cueTerms: cueTerms),
            pageSize: tuning.pageSize)
    }
}
