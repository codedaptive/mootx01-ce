// SendHLC.swift
//
// The one CorpusKit call of `HLCGenerator.send(now:)`. The generator refuses a
// stamp only at the top of its range, (Int64.max, Int32.max), and leaves its state
// unchanged when it does; CorpusKit passes that refusal up as its own
// `CorpusKitError.counterExhausted` rather than trapping or minting a stamp
// (R-295 item 5).

import SubstrateTypes

/// Sends on `generator` at `now`. Throws `CorpusKitError.counterExhausted`, with the
/// generator unchanged, when it has no representable successor.
func sendHLC(_ generator: inout HLCGenerator, now: Int64) throws -> HLC {
    do {
        return try generator.send(now: now)
    } catch HLCError.counterExhausted {
        throw CorpusKitError.counterExhausted
    }
}
