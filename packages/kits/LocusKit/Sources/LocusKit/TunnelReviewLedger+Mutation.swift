// TunnelReviewLedger+Mutation.swift
//
// Recording reviews on a TunnelReviewLedger: one vote per reviewer.

import Foundation

extension TunnelReviewLedger {

    // MARK: Mutation (idempotent per reviewer)

    /// Record the lifecycle reviewer's identity (user accept/reject via
    /// `respondToTunnel`, or the model reviewer that withdrew).
    public mutating func recordReview(by reviewer: String) {
        reviewedBy = reviewer
    }

    /// Record an endorsement. One vote per distinct endorser: a repeat
    /// endorsement by the same id updates `at`/`tier` only and returns
    /// false (idempotent); a new endorser inserts sorted and returns true.
    @discardableResult
    public mutating func recordEndorsement(by: String, atISO: String, tier: Int) -> Bool {
        Self.upsert(&endorsements, TunnelReviewEntry(by: by, atISO: atISO, tier: tier))
    }

    /// Record a model objection. Same one-vote-per-reviewer rule as
    /// endorsements.
    @discardableResult
    public mutating func recordObjection(by: String, atISO: String, tier: Int) -> Bool {
        Self.upsert(&objections, TunnelReviewEntry(by: by, atISO: atISO, tier: tier))
    }

    private static func upsert(
        _ list: inout [TunnelReviewEntry], _ entry: TunnelReviewEntry
    ) -> Bool {
        if let i = list.firstIndex(where: { $0.by == entry.by }) {
            list[i] = entry
            return false
        }
        list.append(entry)
        list.sort { $0.by.utf8Lexicographic($1.by) }
        return true
    }
}
