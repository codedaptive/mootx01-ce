// SystemTelemetrySample.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

// MARK: - SystemTelemetry

public struct SystemTelemetrySample: Sendable {
    public let cpuPercent: Float
    public let memoryUsedBytes: UInt64
    public let diskFreeBytes: UInt64
    public let networkUpBytes: UInt64
    public let networkDownBytes: UInt64
    public let batteryLevel: Float
    public let thermalState: Int    // 0 nominal, 1 fair, 2 serious, 3 critical
    public let captureTime: TimeInterval

    public init(cpuPercent: Float, memoryUsedBytes: UInt64,
                diskFreeBytes: UInt64, networkUpBytes: UInt64,
                networkDownBytes: UInt64, batteryLevel: Float,
                thermalState: Int, captureTime: TimeInterval) {
        self.cpuPercent = cpuPercent
        self.memoryUsedBytes = memoryUsedBytes
        self.diskFreeBytes = diskFreeBytes
        self.networkUpBytes = networkUpBytes
        self.networkDownBytes = networkDownBytes
        self.batteryLevel = batteryLevel
        self.thermalState = thermalState
        self.captureTime = captureTime
    }
}
