// TunnelReviewEntry.swift
//
// One entry of the tunnel review ledger (TunnelReviewLedger.swift has the
// wire shape and the determinism contract).

import Foundation

// MARK: - Ledger entry

/// One endorsement or objection: who, when (canonical ISO-8601 UTC
/// whole seconds), and under which contradiction-tier lens.
public struct TunnelReviewEntry: Sendable, Equatable {
    /// Reviewer identity, e.g. "apple-onboard", "claude",
    /// "dream-adjudicator@1". The model FAMILY used by the review-queue
    /// diversity bonus is the prefix before the first "-" or ":".
    public let by: String
    /// Canonical ISO-8601 UTC timestamp (whole seconds). Kept as a
    /// string: the canonical format sorts lexicographically in
    /// chronological order, so recency comparisons never re-parse.
    public let atISO: String
    /// Contradiction-tier lens judged (1 typed / 2 structural / 3 value).
    public let tier: Int

    public init(by: String, atISO: String, tier: Int) {
        self.by = by
        self.atISO = atISO
        self.tier = tier
    }
}
