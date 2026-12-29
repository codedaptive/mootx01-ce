// GeniusLocusKit+fetchDenseLane.swift — GeniusLocusKit
//
// Part of the FETCH stage of the union-best recall; GeniusLocusKit+recallFetch.swift's
// header gives the stage's read order.

import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SynapseKit

extension GeniusLocusKit {
    /// The dense lane per signal: the nearest list per held provider (the
    /// farthest for an anti-similar signal), the discrimination factor from
    /// the nearest pass, the dark-signal markers, and the consensus fold
    /// steered by the `dense:<modelID>` lane weights. Returns one dense hit
    /// per distinct id in first-seen order. Under a named scope (`scope`
    /// non-nil) the nearest and farthest passes rank only the scope's
    /// stored rows and take their top-k from those (CorpusKit's `within:`
    /// reads); without one they rank the whole estate.
    func fetchDenseLane(
        corpus: CorpusContentEngine, text: String, request: GLKRecallRequest, frontierK: Int,
        scope: Set<String>?, laneWeight: (String) -> Float, into f: inout RecallFetched
    ) async -> [RecallHit] {
        // ANTI-SIMILARITY: a dense lane whose `dense:<modelID>` key is in the
        // Shape's `antiSimilarLanes` surfaces the farthest sources; the
        // nearest pass alone runs when no lane is anti-similar.
        let antiSimilarLanes = request.recallShape?.antiSimilarLanes ?? []
        let fMetric = floatMetric(for: request.recallShape)
        let nearestWithDisc: [(modelID: String, outcome: FloatLaneOutcome, discrimination: FloatDiscriminationSignal?)]
        if let scope {
            nearestWithDisc = await corpus.floatNearestPerSignalWithDiscrimination(
                query: text, queryVectors: f.queryEmbeddings, limit: frontierK, metric: fMetric, within: scope)
        } else {
            nearestWithDisc = await corpus.floatNearestPerSignalWithDiscrimination(
                query: text, queryVectors: f.queryEmbeddings, limit: frontierK, metric: fMetric)
        }
        f.reads.denseNearestReads += 1
        let nearest: [(modelID: String, outcome: FloatLaneOutcome)] =
            nearestWithDisc.map { (modelID: $0.modelID, outcome: $0.outcome) }
        let perSignal: [(modelID: String, outcome: FloatLaneOutcome)]
        if antiSimilarLanes.isEmpty {
            perSignal = nearest
        } else {
            let farthest: [(modelID: String, outcome: FloatLaneOutcome)]
            if let scope {
                farthest = await corpus.floatFarthestPerSignal(query: text, limit: frontierK, metric: fMetric, within: scope)
            } else {
                farthest = await corpus.floatFarthestPerSignal(query: text, limit: frontierK, metric: fMetric)
            }
            f.reads.denseNearestReads += 1
            var farthestByModel: [String: FloatLaneOutcome] = [:]
            for entry in farthest { farthestByModel[entry.modelID] = entry.outcome }
            perSignal = nearest.map { entry in
                if antiSimilarLanes.contains("dense:\(entry.modelID)"), let far = farthestByModel[entry.modelID] {
                    return (modelID: entry.modelID, outcome: far)
                }
                return entry
            }
        }
        // The discrimination factor: the mean relative spread of the nearest
        // pass's hit signals over the saturation threshold 0.15 (3× the
        // measured saturated-regime mean of ~0.05), a linear ramp capped at 1.
        let saturationThreshold: Float = 0.15
        let spreads = nearestWithDisc.compactMap { $0.discrimination?.relativeSpread }
        if !spreads.isEmpty {
            f.denseDiscriminationFactor = min(1.0, (spreads.reduce(0, +) / Float(spreads.count)) / saturationThreshold)
        }

        var perSignalLists: [(modelID: String, list: [(id: String, score: Float)])] = []
        var denseOrder: [String] = []
        var denseSeen: Set<String> = []
        for (idx, entry) in perSignal.enumerated() {
            let modelID = entry.modelID
            switch entry.outcome {
            case .hits(let matches):
                // A signal excluded by the Shape (w == 0) claims no provenance.
                let signalVotes = laneWeight("dense:\(modelID)") != 0
                var ranked: [(id: String, score: Float)] = []
                ranked.reserveCapacity(matches.count)
                for m in matches {
                    // Cosine in [−1, 1] mapped to [0, 1] as (sim + 1) / 2.
                    let dense = max(0, min(1, (m.similarity + 1) / 2))
                    ranked.append((id: m.itemID, score: dense))
                    if denseSeen.insert(m.itemID).inserted { denseOrder.append(m.itemID) }
                    if signalVotes { f.denseSignalsByID[m.itemID, default: []].append(modelID) }
                }
                perSignalLists.append((modelID: modelID, list: ranked))
            case .unavailableProviderOptOut:
                if idx == 0 { f.denseLaneExplainerTag = "dark:providerOptOut" }
                f.denseDarkSignals.append((reason: "providerOptOut", modelID: modelID))
            case .unavailableNoFloatRows:
                if idx == 0 { f.denseLaneExplainerTag = "dark:noFloatRows" }
                f.denseDarkSignals.append((reason: "noFloatRows", modelID: modelID))
            case .unavailableNoVocabHit:
                if idx == 0 { f.denseLaneExplainerTag = "dark:vocabMiss" }
                f.denseDarkSignals.append((reason: "vocabMiss", modelID: modelID))
            case .emptyQuery:
                if idx == 0 { f.denseLaneExplainerTag = "dark:emptyQuery" }
            case .storeError:
                // A store error is transient: this record must not serve a
                // later call.
                f.transientFailure = true
                if idx == 0 { f.denseLaneExplainerTag = "dark:storeError" }
                f.denseDarkSignals.append((reason: "storeError", modelID: modelID))
            }
        }

        // The consensus fold, steered by `dense:<modelID>` (k = 60): each
        // list's reciprocal-rank term scaled by its weight (0 excludes the
        // list, < 0 subtracts); the boost is the mass beyond the single best
        // weighted term; the column is the max cosine over forwarding
        // (w > 0) signals.
        let consensusK = 60
        var totalRRF: [String: Float] = [:]
        var bestTerm: [String: Float] = [:]
        var cosineByID: [String: Float] = [:]
        for entry in perSignalLists {
            let w = laneWeight("dense:\(entry.modelID)")
            if w == 0 { continue }
            for (rank, item) in entry.list.enumerated() {
                let term = w * Float(1.0 / Double(consensusK + rank + 1))
                totalRRF[item.id, default: 0] += term
                #if MOOTX01_DEVELOPER
                f.denseCosineBySignalByID[item.id, default: [:]][entry.modelID] = item.score
                #endif
                if term > (bestTerm[item.id] ?? -.greatestFiniteMagnitude) { bestTerm[item.id] = term }
                if w > 0 { cosineByID[item.id] = max(cosineByID[item.id] ?? 0, item.score) }
            }
        }
        // Cosines quantised to 2 dp: provider training varies the mean cosine
        // by ~0.003 between two estates of one seed, so the content tie-break,
        // not float noise, decides a boundary item.
        var hits: [RecallHit] = []
        hits.reserveCapacity(denseOrder.count)
        for id in denseOrder {
            let dense = ((cosineByID[id] ?? 0) * 100).rounded() / 100
            let boost = max(0, (totalRRF[id] ?? 0) - (bestTerm[id] ?? 0))
            hits.append(RecallHit(
                id: id, drawer: nil, sources: [.vectorDense],
                score: RecallScoreVector(locus: 0, bm25: 0, vector: 0, fieldFit: 0, coOccurrence: 0, temporal: 0,
                                         graph: 0, preference: 0, redundancyPenalty: 0, final: dense + boost,
                                         dense: dense),
                explanation: ["vectorDense"]))
        }
        return hits
    }
}
