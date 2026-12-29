// FactReviewOutcomePayload.swift
//
// The body of `POST /api/lane/facts/review` (MOOT_MGR_SPEC §17.3, feature 13),
// answered after a successful `moot_review_fact` result. Under R-370 a
// successful review reply need not echo the caller's arguments, so nothing echoed
// is read: the outcome is the request moot-mgr sent.

/// The reviewed fact and the decision moot-mgr sent, written as camelCase.
struct FactReviewOutcomePayload: Encodable, Equatable {
    let factId: String
    let decision: String

    /// The outcome of `request`: its lowercased id and its decision.
    init(request: LaneReviewRequest) {
        factId = request.id
        decision = request.decision
    }
}
