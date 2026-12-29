// FederationStateActor+Clock.swift
//
// The wall clock FederationStateActor's HLC generator reads.

import Foundation
import SubstrateTypes

extension FederationStateActor {
    /// Wall-clock milliseconds for the HLC generator. lastPushAt, lastPullAt
    /// and the ISO 8601 stamps read Date() separately.
    func nowMillis() -> Int64 {
        EpochMillis.from(Date())
    }
}
