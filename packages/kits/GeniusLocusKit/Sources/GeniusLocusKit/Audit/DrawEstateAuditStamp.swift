// DrawEstateAuditStamp.swift
//
// GeniusLocusKit's mapping of `Estate.drawAuditStamp(nowMillis:)`. Every stamp
// GeniusLocusKit gives the audit entries it appends itself (grant lifecycle,
// sensitivity audit, physical-removal expunge) comes from the estate's one
// generator (SUBSTRATETYPES_SPEC I-28). The generator refuses a
// draw only when it is exhausted, and draws nothing when it does; GeniusLocusKit
// passes that refusal up as its own `GeniusLocusKitError.counterExhausted`
// rather than minting a stamp (R-295).

import LocusKit
import SubstrateTypes

/// Draws one stamp from `estate`'s audit-log generator with `nowMillis` as the
/// physical floor. Throws `GeniusLocusKitError.counterExhausted`, with nothing
/// drawn, when the generator is exhausted; any other error passes through.
func drawEstateAuditStamp(_ estate: LocusKit.Estate, nowMillis: Int64) async throws -> HLC {
    do {
        return try await estate.drawAuditStamp(nowMillis: nowMillis)
    } catch LocusKitError.hlcCounterExhausted {
        throw GeniusLocusKitError.counterExhausted
    }
}
