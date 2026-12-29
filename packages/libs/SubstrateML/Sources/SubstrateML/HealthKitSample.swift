// HealthKitSample.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

// MARK: - HealthKit

public struct HealthKitSample: Sendable {
    public let quantityType: String   // "stepCount", "heartRate", ...
    public let value: Double
    public let unit: String
    public let startDate: TimeInterval
    public let endDate: TimeInterval
    public let sourceDevice: String

    public init(quantityType: String, value: Double, unit: String,
                startDate: TimeInterval, endDate: TimeInterval,
                sourceDevice: String) {
        self.quantityType = quantityType
        self.value = value
        self.unit = unit
        self.startDate = startDate
        self.endDate = endDate
        self.sourceDevice = sourceDevice
    }
}
