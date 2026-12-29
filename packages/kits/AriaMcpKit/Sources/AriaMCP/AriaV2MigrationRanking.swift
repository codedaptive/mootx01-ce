// AriaV2MigrationRanking.swift — one ranked migration branch.

import AriaMCPWire
import Foundation

public struct AriaV2MigrationRanking: Sendable, Equatable {
    public let branchID: UUID
    public let planName: String
    public let combinedScore: Double
    public let recallOverlap: Double
    public let meanReciprocalRank: Double
}
