// HLCGenerator+Stamp.swift
//
// The draw for a write stamp from a store's generator: a send whose
// counter-exhausted refusal is surfaced as LocusKit's own error (R-295). The
// seam and the upgrade backfills map it through `InboundSyncStorage.clockRefusal()`.

import SubstrateTypes

extension HLCGenerator {

    /// Draws one stamp for a locally-originated write (`send(now:)`).
    ///
    /// - Throws: `LocusKitError.hlcCounterExhausted` when the generator's last
    ///   stamp has no representable successor; the generator state is then
    ///   unchanged and the caller writes nothing. Any other error `send`
    ///   throws is rethrown as it is.
    mutating func stamp(now: Int64) throws -> HLC {
        do {
            return try send(now: now)
        } catch HLCError.counterExhausted {
            throw LocusKitError.hlcCounterExhausted
        }
    }
}
