import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    /// Fuse ranked lane lists through the Ranker: the hybrid and corpus-only
    /// scoring (ruling 2026-09-29: no recall path scores on its own). Every
    /// id any lane listed becomes one row carrying each lane's score column
    /// and 1-based rank; the Ranker applies `formula`, the selector orders
    /// the rows, and the signal log, when configured, receives every row.
    ///
    /// Two selectors, chosen by the formula:
    /// - `raw` is the ORDERED LIST MERGE: a row's `final` is the score of the
    ///   first list that holds it (lane priority: the lists' order), and the
    ///   selector is that priority order, each list in its own order, dedup
    ///   by id, cut at `limit`. No rank math.
    /// - every other formula (`rrf`: `Σ_lane w_lane / (k + rank)`, Double
    ///   accumulation in lane order, one narrowing to Float; or any formula a
    ///   Shape or the manifest names, the columns this lane never fills
    ///   reading 0) sorts by score descending, ties by content-derived key
    ///   (stable across replay runs because drawer content is deterministic
    ///   for a given seed, unlike UUIDs minted fresh on each import; the id
    ///   when no content), and cuts at `limit`. A row listed only by lanes at
    ///   weight 0 is not returned: such a lane votes for nothing.
    ///
    /// `lists` pairs each lane key (`"locus"`, `"bm25"`, `"hamming"`) with its
    /// ranked items; the key names the row column and the source bit the
    /// lane fills and the Shape weight the formula applies.
    internal static func fuseLaneLists(
        _ lists: [(lane: String, items: [(id: String, score: Float)])],
        formula: RecallFormula,
        parameters: [String: Float],
        laneWeight: @escaping (String) -> Float,
        query: String,
        scoring: GLKRecallScoring,
        limit: Int,
        contentKeyMap: [String: String] = [:],
        logPath: String? = nil,
        logRunID: String? = nil,
        manifestParameters: [String: Float] = [:],
        shapeParameters: [String: Float] = [:]
    ) -> [(id: String, score: Float)] {
        var rows = RecallCandidateBuffer(capacity: lists.reduce(0) { $0 + $1.items.count })
        var ranks: [String: [String: Int]] = [:]
        var weightedLanes: Set<String> = []
        // The lane-priority merge order (the `raw` selector) and the ids
        // already entered, so a row's `final` is the FIRST list's score.
        var mergeOrder: [String] = []
        var entered: Set<String> = []
        for (lane, items) in lists {
            if laneWeight(lane) != 0 { weightedLanes.insert(lane) }
            for (position, item) in items.enumerated() {
                let entering = entered.insert(item.id).inserted
                if entering { mergeOrder.append(item.id) }
                // `merge` keeps the max of each column and of `final`; a later
                // list contributes its lane column and 0 to `final`, so `final`
                // stays the entering list's score.
                let final: Float = entering ? item.score : 0
                let sv: RecallScoreVector
                let bit: UInt16
                switch lane {
                case "locus":
                    sv = RecallScoreVector(locus: item.score, bm25: 0, vector: 0, fieldFit: 0, coOccurrence: 0,
                                           temporal: 0, graph: 0, preference: 0, redundancyPenalty: 0, final: final)
                    bit = RecallCandidateBuffer.bitLocusBitmap
                case "bm25":
                    sv = RecallScoreVector(locus: 0, bm25: item.score, vector: 0, fieldFit: 0, coOccurrence: 0,
                                           temporal: 0, graph: 0, preference: 0, redundancyPenalty: 0, final: final)
                    bit = RecallCandidateBuffer.bitCorpusBM25
                default:
                    sv = RecallScoreVector(locus: 0, bm25: 0, vector: item.score, fieldFit: 0, coOccurrence: 0,
                                           temporal: 0, graph: 0, preference: 0, redundancyPenalty: 0, final: final)
                    bit = RecallCandidateBuffer.bitVectorHamming
                }
                rows.merge(hit: RecallHit(id: item.id, drawer: nil, sources: [], score: sv, explanation: []),
                           sourceBit: bit)
                // The first listing of an id in a lane is its rank there.
                if ranks[item.id, default: [:]][lane] == nil { ranks[item.id, default: [:]][lane] = position + 1 }
            }
        }
        rows.recordLaneRanks(ranks)
        let lanes = lists.map(\.lane)
        let context = RecallRankContext(
            formula: formula, parameters: parameters, scoring: scoring, query: query,
            budget: nil, laneWeight: laneWeight, denseDiscriminationFactor: 1.0, pinned: [], rating: [],
            rrfLanes: lanes, logPath: logPath, logRunID: logRunID, denseSignals: [:])
        // Populated slots only: the buffer's arrays are capacity-sized and
        // the unused tail carries empty ids.
        let slotByID = Dictionary(uniqueKeysWithValues: (0..<rows.count).map { (rows.ids[$0], $0) })
        // The log scores every formula over these rows; the lane lists carry
        // no proposal membership, so no technique masks a row.
        let techniques = RecallTechnique.everyFormula(manifest: manifestParameters, shape: shapeParameters)
        let (_, ranked) = RecallRanker.rank(rows: rows, context: context, techniques: techniques) { scores in
            if formula == .raw {
                return Array(mergeOrder.prefix(limit).compactMap { slotByID[$0] })
            }
            let voters = (0..<rows.count).filter { idx in
                lanes.contains { lane in weightedLanes.contains(lane) && (rows.laneRank[lane]?[idx] ?? 0) > 0 }
            }
            let ordered = voters.sorted { x, y in
                if scores[x] != scores[y] { return scores[x] > scores[y] }
                return tiebreakKey(contentKeyMap[rows.ids[x]], rows.ids[x])
                    < tiebreakKey(contentKeyMap[rows.ids[y]], rows.ids[y])
            }
            return Array(ordered.prefix(limit))
        }
        return ranked.map { (id: $0.id, score: $0.score) }
    }
}
