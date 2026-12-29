// SendStamp.swift
//
// GeniusLocusKit's mapping of `HLCGenerator.send(now:)`. The generator refuses a
// stamp only at the top of its range, (Int64.max, Int32.max), and leaves its state
// unchanged when it does; GeniusLocusKit passes that refusal up as its own
// `GeniusLocusKitError.counterExhausted` rather than trapping or minting a stamp
// (R-295).

import SubstrateTypes

/// Sends on `generator` at `now`. Throws `GeniusLocusKitError.counterExhausted`,
/// with the generator unchanged, when it has no representable successor.
func sendStamp(_ generator: inout HLCGenerator, now: Int64) throws -> HLC {
    do {
        return try generator.send(now: now)
    } catch HLCError.counterExhausted {
        throw GeniusLocusKitError.counterExhausted
    }
}
