// GeniusLocusKit+unionBestFetchKey.swift — GeniusLocusKit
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
    /// The fetch key of `request` on `handle` at `frontierK`, the BM25 list
    /// cap `bm25ListCap` and this coordinator's `lexicalDepth`.
    func unionBestFetchKey(
        handle: EstateHandle, request: GLKRecallRequest, frontierK: Int, bm25ListCap: Int,
        laneWeights: [String: Float]
    ) -> RecallFetchKey {
        RecallFetchKey(estate: handle.estateUUID, request: request, frontierK: frontierK, bm25ListCap: bm25ListCap,
                       lexicalDepth: lexicalDepth, binaryMetric: binaryMetric(for: request.recallShape),
                       floatMetric: floatMetric(for: request.recallShape), laneWeights: laneWeights)
    }
}
