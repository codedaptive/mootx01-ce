// AriaV2DiscardOutcome.swift — one branch discard outcome.

import AriaMCPWire
import Foundation

public struct AriaV2DiscardOutcome: Sendable, Equatable {
    public let branchID: UUID
    public let status: AriaV2DiscardOutcomeStatus
}
