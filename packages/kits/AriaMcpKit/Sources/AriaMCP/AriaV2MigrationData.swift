// AriaV2MigrationData.swift — the typed migration-run result.

import AriaMCPWire
import Foundation

public struct AriaV2MigrationData: Sendable, Equatable {
    public let reports: [AriaV2BenchmarkReport]
    public let winnerBranchID: UUID?
    public let winnerPlanName: String?
    public let rankings: [AriaV2MigrationRanking]
    public let disqualified: [AriaV2DisqualifiedMigration]
}
