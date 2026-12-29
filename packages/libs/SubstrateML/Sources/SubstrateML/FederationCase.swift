// FederationCase.swift
//
// Part of the tier contribution fingerprint; the overview is in TierContributionFingerprint.swift.

import Foundation
import SubstrateTypes
import SubstrateKernel

public enum FederationCase: UInt32, Sendable {
    case household = 1
    case fleet     = 2
    case industry  = 3
}
