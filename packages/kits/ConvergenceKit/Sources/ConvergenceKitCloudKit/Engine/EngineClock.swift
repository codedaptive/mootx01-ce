// EngineClock.swift
//
// Wall-clock helper for CloudKitStateActor. nowMillis() supplies the wall
// time that the actor's HLCGenerator (CloudKitStateActor.swift) mints from.

import Foundation
import SubstrateTypes

extension CloudKitStateActor {

    /// Current wall-clock in milliseconds, passed explicitly into
    /// the HLC generator. The push cycle also reads Date() for lastPushAt;
    /// the pull cycle reads it once at its start for its cycle timestamps.
    func nowMillis() -> Int64 {
        EpochMillis.from(Date())
    }
}
