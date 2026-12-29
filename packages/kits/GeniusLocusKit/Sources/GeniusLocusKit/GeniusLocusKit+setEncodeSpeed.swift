// GeniusLocusKit+setEncodeSpeed.swift
//
// Sets the encode speed of an estate's corpus drain (the drains: GeniusLocusKit+drainStatuses.swift).

import CorpusKit
import Foundation
import LocusKit
import SubstrateML

extension GeniusLocusKit {
    /// Set the encode SPEED (drain QoS) for the estate's corpus drain, mapping
    /// the `mode` arg of an import (`foreground` / `background`) onto the
    /// Corpus's `encodeSpeed`. No-op when no Corpus is registered (a bare
    /// estate has no encode drain). Affects embed task groups spawned after this
    /// call.
    public func setEncodeSpeed(_ speed: EncodeSpeed, for handle: EstateHandle) async {
        // Map the GLK-facing enum onto CorpusKit's at the composition boundary.
        let corpusSpeed: CorpusKit.EncodeSpeed = (speed == .background) ? .background : .foreground
        await corpusKits[handle]?.setEncodeSpeed(corpusSpeed)
    }
}
