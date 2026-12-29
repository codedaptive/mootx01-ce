// AriaV2BenchmarkReport.swift — one migration branch's benchmark report.

import AriaMCPWire
import Foundation

public struct AriaV2BenchmarkReport: Sendable, Equatable {
    public let branchID: UUID
    public let queryCount: Int
    public let recallOverlap: Double
    public let recallPrecision: Double
    public let meanReciprocalRank: Double
    public let notFoundInBranch: [String]
    public let newInBranch: [String]
    public let evaluatedAt: String
}
