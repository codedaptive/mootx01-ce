// PreferenceObservation.swift
//
// One Bradley-Terry preference observation; the overview is in BradleyTerry.swift.

import Foundation
import SubstrateTypes

/// One preference observation from a RecallTrace. The `winner`
/// was selected by the user/agent; the `losers` were surfaced in
/// the same candidate set but ignored.
public struct PreferenceObservation: Sendable {
    public let winnerID: UUID
    public let losers: [UUID]
    public let weight: Double          // typically 1.0 per RecallTrace

    public init(winnerID: UUID, losers: [UUID], weight: Double = 1.0) {
        self.winnerID = winnerID
        self.losers = losers
        self.weight = weight
    }
}
