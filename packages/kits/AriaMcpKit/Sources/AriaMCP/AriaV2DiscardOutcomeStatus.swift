// AriaV2DiscardOutcomeStatus.swift — the status of one branch discard.

import AriaMCPWire
import Foundation

public enum AriaV2DiscardOutcomeStatus: String, Sendable, Equatable {
    case discarded, alreadyDiscarded = "already_discarded", winnerSkipped = "winner_skipped", unknown, failed
}
