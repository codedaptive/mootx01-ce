import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {
    /// Whether `handle` is still the open whose span generation was read as
    /// `generation`: false when the estate closed since (the generation is
    /// dropped) or closed and reopened (a fresh generation is assigned).
    /// `open` assigns the generation before the estate is wired, so the
    /// fact-vector paths and the span-encoder lane (a watched encoder, a
    /// bulk load) can fence on it from their first read.
    func isSameOpen(_ handle: EstateHandle, _ generation: UInt64?) -> Bool {
        generation != nil && derivedRebuildGenerations[handle] == generation
    }
}
