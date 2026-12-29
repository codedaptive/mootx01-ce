// GeniusLocusKit+scopedBinaryNearest.swift — GeniusLocusKit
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
    /// The top `limit` of `payloads` (item id → stored engram) by the binary
    /// metric, nearest first, ties by item id ascending. Each match carries
    /// the values the lane and the Hamming back-fill read: Hamming, the
    /// popcount distance and no score; Jaccard, `score` = the similarity
    /// (as `Float`, widened) and `distance = round((1 − score) × 256)`. A
    /// payload that is not an engram is skipped. `generation` is 0: the
    /// lane reads only `itemID`, `distance` and `score`.
    static func scopedBinaryNearest(
        probe: Engram, payloads: [String: VectorPayload], modelID: String, metric: DenseMetric, limit: Int
    ) -> [VectorMatch] {
        guard limit > 0 else { return [] }
        let jaccard: Bool = { if case .binary(.jaccard) = metric { return true }; return false }()
        var scored: [(match: VectorMatch, similarity: Float)] = []
        scored.reserveCapacity(payloads.count)
        for (id, payload) in payloads {
            guard let stored = try? payload.asEngram() else { continue }
            if jaccard {
                let similarity = Float(EngramLib.jaccardSimilarities(probe: probe, candidates: [stored])[0])
                scored.append((VectorMatch(itemID: id, distance: Int(((1 - Double(similarity)) * 256).rounded()),
                                           modelID: modelID, generation: 0, score: Double(similarity)), similarity))
            } else {
                let distance = EngramLib.distance(probe, stored)
                scored.append((VectorMatch(itemID: id, distance: distance, modelID: modelID, generation: 0),
                               Float(256 - distance) / 256.0))
            }
        }
        scored.sort { a, b in
            if a.similarity != b.similarity { return a.similarity > b.similarity }
            return a.match.itemID < b.match.itemID
        }
        return scored.prefix(limit).map(\.match)
    }
}
