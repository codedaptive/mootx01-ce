// CrossEncoderStage+poolOrder.swift — GeniusLocusKit
//
// Part of the retrieval-time cross-encoder stage; CrossEncoderStage.swift's
// header describes the stage.

import Foundation
import CorpusKit
import LocusKit

extension CrossEncoderStage {
    /// The rows in the order the pool takes them under `pick`, every row
    /// once; the caller cuts at the pool size.
    ///
    /// - `.score`: raw score descending, ties by id ascending (the Ranker's
    ///   tie rule); a NaN raw score sorts below every number.
    /// - `.legacy`: best lane rank ascending, ties by id ascending.
    ///
    /// Both orders are total over distinct ids, so the result is deterministic.
    public static func poolOrder(_ rows: [PoolRow], pick: CrossEncoderCandidatePick) -> [String] {
        switch pick {
        case .legacy:
            let best = rows.map(\.bestLaneRank)
            return rows.indices.sorted { a, b in
                if best[a] != best[b] { return best[a] < best[b] }
                return rows[a].id < rows[b].id
            }.map { rows[$0].id }
        case .score:
            return rows.indices.sorted { a, b in
                let ra = rows[a].raw, rb = rows[b].raw
                switch (ra.isNaN, rb.isNaN) {
                case (false, true): return true
                case (true, false): return false
                case (false, false) where ra != rb: return ra > rb
                default: return rows[a].id < rows[b].id
                }
            }.map { rows[$0].id }
        }
    }
}
