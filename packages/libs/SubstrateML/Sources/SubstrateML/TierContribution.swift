// TierContribution.swift
//
// Part of the tier contribution fingerprint; the overview is in TierContributionFingerprint.swift.

import Foundation
import SubstrateTypes
import SubstrateKernel

public struct TierContribution: Sendable, Equatable {
    public let estateUUID: UUID
    public let federationCase: FederationCase
    public let rowCount: UInt32
    public let aggregate: Fingerprint256
    public let hlc: HLC

    public init(estateUUID: UUID, federationCase: FederationCase,
                rowCount: UInt32, aggregate: Fingerprint256, hlc: HLC) {
        self.estateUUID = estateUUID
        self.federationCase = federationCase
        self.rowCount = rowCount
        self.aggregate = aggregate
        self.hlc = hlc
    }
}
