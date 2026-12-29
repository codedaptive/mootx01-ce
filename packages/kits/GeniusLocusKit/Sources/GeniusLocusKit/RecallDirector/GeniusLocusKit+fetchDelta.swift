// GeniusLocusKit+fetchDelta.swift — GeniusLocusKit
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
    /// Fetch the per-call cells a record lacks: the
    /// span rows of every pool row and the ratings. Both depend only on the
    /// pool and the question, so a cached record extends to a later call
    /// whose technique reads them.
    func fetchDelta(
        _ needs: RecallNeeds, request: GLKRecallRequest, sketch: RecallQuerySketch,
        estate: LocusKit.Estate, handle: EstateHandle, laneWeight: (String) -> Float,
        into f: inout RecallFetched
    ) async throws {
        let ids = Array(f.merged.ids.prefix(f.merged.count))
        if needs.fill.contains(.span) {
            await fetchSpanRows(ids: ids, sketch: sketch, handle: handle, laneWeight: laneWeight, into: &f)
        }
        if needs.fill.contains(.ratings), !f.ratingsFetched {
            let rows = try await estate.recallRatings(ids: ids)
            f.reads.ratingReads += 1
            f.ratingsFetched = true
            for (id, row) in rows { f.ratingByID[id] = Float(row.rating) }
        }
        if request.chestDiversity == nil, !f.preferenceFetched {
            f.chestDiversityPreference = try? await preferenceTable(for: handle)
                .setting(EstatePreferenceKey.chestRecallDiversity.rawValue)
            f.reads.preferenceReads += 1
            f.preferenceFetched = true
        }
        f.needs = f.needs.union(needs)
    }
}
