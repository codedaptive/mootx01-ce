// TunnelReviewOutcomePayload.swift
//
// The body of `POST /api/lane/proposals/review` (MOOT_MGR_SPEC §17.3, feature
// 14), answered after a successful `moot_review_tunnel` result. Under R-370 the
// user-verdict reply is an empty object, so nothing in it is read: the outcome
// is the request moot-mgr sent.

/// The reviewed tunnel and the decision moot-mgr sent, written as camelCase.
struct TunnelReviewOutcomePayload: Encodable, Equatable {
    let tunnelId: String
    let decision: String

    /// The outcome of `request`: its lowercased id and its decision.
    init(request: LaneReviewRequest) {
        tunnelId = request.id
        decision = request.decision
    }
}
