// ReviewQueueEntry.swift
//
// One proposed tunnel's review-queue ranking inputs. The ordering and
// weight contracts are in ReviewQueueRanking.swift.

import Foundation
import LocusKit

/// One proposed tunnel's ranking inputs, precomputed by the caller
/// (typically from a `Tunnel` + its parsed `TunnelReviewLedger` via
/// `entry(for:)`).
public struct ReviewQueueEntry: Sendable, Equatable {
    public let tunnelID: String
    /// Decline-matrix tier of the label family (1/2/3). Labels outside
    /// the families (`hunter: …`, foreign) rank in the weakest band
    /// (3): they are lexical-or-unknown claims, and an unknown claim
    /// must never outrank a typed proof.
    public let tier: Int
    /// Bit 15 — floats to the top of its tier band.
    public let contested: Bool
    /// `ReviewQueueRanking.endorsementWeight` output.
    public let weight: Double
    /// Canonical ISO-8601 recency key (lexicographic order IS
    /// chronological order for the canonical format): the latest ledger
    /// activity when model review happened, else the filing instant.
    public let recencyISO: String

    public init(
        tunnelID: String, tier: Int, contested: Bool,
        weight: Double, recencyISO: String
    ) {
        self.tunnelID = tunnelID
        self.tier = tier
        self.contested = contested
        self.weight = weight
        self.recencyISO = recencyISO
    }
}
