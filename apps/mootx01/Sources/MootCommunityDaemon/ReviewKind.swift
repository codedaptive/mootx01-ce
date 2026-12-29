// ReviewKind.swift
// Review session kind for the review-family endpoints (CORE-05), byte-shape-exact from Contracts/community-1.1/contract.json.

/// The three review session kinds defined by the contract.
///
/// Wire values are lowercase strings: "morning", "endOfDay", "weekly".
public enum ReviewKind: String, Sendable, Codable, CaseIterable {
    case morning    = "morning"
    case endOfDay   = "endOfDay"
    case weekly     = "weekly"
}
