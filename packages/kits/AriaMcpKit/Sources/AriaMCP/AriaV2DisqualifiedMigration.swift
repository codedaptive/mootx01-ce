// AriaV2DisqualifiedMigration.swift — one disqualified migration branch.

import AriaMCPWire
import Foundation

public struct AriaV2DisqualifiedMigration: Sendable, Equatable {
    public let branchID: UUID
    public let planName: String
    public let lostConcepts: [String]
}
