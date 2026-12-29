// GeniusLocusKit+fetchBodies.swift — GeniusLocusKit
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
    /// Read the bodies of `ids` the record does not hold, in one
    /// `hydrateBodies` call, and keep them on the record.
    func fetchBodies(_ ids: [String], estate: LocusKit.Estate, into f: inout RecallFetched) async throws {
        let missing = ids.filter { f.bodyByID[$0] == nil }
        guard !missing.isEmpty else { return }
        // Callers pass pool members (buffer.ids, built from the tombstone-filtered lanes),
        // so no tombstone read is needed here.
        let bodies = try await estate.hydrateBodies(ids: missing)
        f.reads.bodyReads += 1
        for d in bodies { f.bodyByID[d.id] = d.content }
    }
}
