// CoreLocationSample.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

// MARK: - CoreLocation

public struct CoreLocationSample: Sendable {
    public let latitude: Double
    public let longitude: Double
    public let altitude: Double
    public let speed: Double
    public let course: Double
    public let timestamp: TimeInterval
    public let horizontalAccuracy: Double

    public init(latitude: Double, longitude: Double, altitude: Double,
                speed: Double, course: Double, timestamp: TimeInterval,
                horizontalAccuracy: Double) {
        self.latitude = latitude
        self.longitude = longitude
        self.altitude = altitude
        self.speed = speed
        self.course = course
        self.timestamp = timestamp
        self.horizontalAccuracy = horizontalAccuracy
    }
}
