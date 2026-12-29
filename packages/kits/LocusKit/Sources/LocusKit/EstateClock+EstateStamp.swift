// EstateClock+EstateStamp.swift
//
// The draw of an audit stamp written outside `DrawerStore`: the seam's
// re-grades and ledgered erases, and the upgrade backfills.

import Foundation
import SubstrateTypes

extension EstateClock {

    package static func estateStamp(estateText: String, now: Date) throws -> HLC {
        do {
            return try shared(estateText: estateText).stamp(now: EpochMillis.from(now))
        } catch LocusKitError.hlcCounterExhausted {
            throw InboundSyncStorage.clockRefusal()
        }
    }
}
