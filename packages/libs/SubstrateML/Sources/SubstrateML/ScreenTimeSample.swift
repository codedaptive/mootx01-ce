// ScreenTimeSample.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

// MARK: - ScreenTime

public struct ScreenTimeSample: Sendable {
    public let appBundleId: String
    public let categoryIdentifier: String
    public let usageSeconds: Int
    public let pickups: Int
    public let notifications: Int
    public let windowStart: TimeInterval
    public let windowEnd: TimeInterval

    public init(appBundleId: String, categoryIdentifier: String,
                usageSeconds: Int, pickups: Int, notifications: Int,
                windowStart: TimeInterval, windowEnd: TimeInterval) {
        self.appBundleId = appBundleId
        self.categoryIdentifier = categoryIdentifier
        self.usageSeconds = usageSeconds
        self.pickups = pickups
        self.notifications = notifications
        self.windowStart = windowStart
        self.windowEnd = windowEnd
    }
}
