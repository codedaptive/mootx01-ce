// StreamSourceFlag.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

// MARK: - Shared types

public enum StreamSourceFlag: UInt8, Sendable {
    case healthkit       = 0b0000_0001
    case corelocation    = 0b0000_0010
    case eventkit        = 0b0000_0100
    case screentime      = 0b0000_1000
    case systemTelemetry = 0b0001_0000
    case latticeLookup   = 0b0010_0000
}
