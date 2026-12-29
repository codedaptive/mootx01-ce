// GeniusLocusKit+recallSeamArmed.swift — GeniusLocusKit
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
    /// Whether a single-use recall test seam is armed: the call must read
    /// (the seam fires inside a read), so the cache neither serves nor keeps it.
    var recallSeamArmed: Bool {
        _testForceVectorHammingError != nil || _testForceEmbedError != nil
            || _testForcePoolGetDrawersError != nil || _testForceMMRHydrationError != nil
            || _testForceReturnHydrationError != nil
    }
}
