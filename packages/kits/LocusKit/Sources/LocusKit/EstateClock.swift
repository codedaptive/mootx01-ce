// EstateClock.swift
//
// The one HLC generator an estate's audit stamps come from.

import os
import SubstrateTypes

package final class EstateClock: Sendable {
    private let generator: OSAllocatedUnfairLock<HLCGenerator>

    init(generator: HLCGenerator) {
        self.generator = OSAllocatedUnfairLock(initialState: generator)
    }

    /// Draws one stamp for a locally-originated write (a `send` at `now`).
    ///
    /// - Throws: `LocusKitError.hlcCounterExhausted` when the generator's last
    ///   stamp has no representable successor; the state is then unchanged.
    func stamp(now: Int64) throws -> HLC {
        try generator.withLock { try $0.stamp(now: now) }
    }

    /// Takes `injected`'s node and advances to at least its state: the state
    /// becomes the later (physical, logical) of the clock's own and
    /// `injected`'s, so the clock never moves backward (I-28). The clock stays
    /// the same object, so every holder of it sees the change.
    func adopt(_ injected: HLCGenerator) {
        generator.withLock { current in
            let own = current.currentTime(), given = injected.currentTime()
            let later = (own.physicalTime, own.logicalCount) > (given.physicalTime, given.logicalCount) ? own : given
            current = HLCGenerator(nodeID: injected.nodeID, lastPhysical: later.physicalTime,
                                   lastLogical: later.logicalCount)
        }
    }
}
