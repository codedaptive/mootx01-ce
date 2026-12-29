// TargetTier.swift
//
// Part of the tier-ascending query protocol; the overview is in TierAscendingQuery.swift.

import Foundation
import SubstrateTypes

public enum TargetTier: String, Sendable {
    case peer              = "peer"
    case fleetAggregate    = "fleet_aggregate"
    case industryAggregate = "industry_aggregate"
}
