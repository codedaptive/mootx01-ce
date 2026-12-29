// PeerResponse.swift
//
// Part of the tier-ascending query protocol; the overview is in TierAscendingQuery.swift.

import Foundation
import SubstrateTypes

public struct PeerResponse: Sendable {
    public let peerEstate: UUID
    public let contribution: RecallResult
    public let consumedEpsilon: Float64
    public let consumedDelta: Float64
}
