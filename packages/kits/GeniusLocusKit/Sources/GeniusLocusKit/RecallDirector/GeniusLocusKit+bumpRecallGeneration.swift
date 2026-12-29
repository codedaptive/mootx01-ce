// GeniusLocusKit+bumpRecallGeneration.swift — GeniusLocusKit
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
    /// Bump the recall mutation generation of `handle`: every write verb,
    /// duty run and registration that can change what a recall reads calls
    /// it, so a cached fetch from before the write never serves after it.
    func bumpRecallGeneration(_ handle: EstateHandle) {
        recallGenerations[handle, default: 0] &+= 1
        recallFetchCaches[handle] = nil
    }
}
