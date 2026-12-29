// ProposalReviewListArguments.swift
//
// The arguments of `moot_connection_proposals` for `GET /api/lane/proposals`.

/// `{"limit": 500}`: the proposed connections, up to the daemon's largest
/// limit. `ProposalReviewListPayload` treats a list of `limit` edges as
/// possibly cut.
struct ProposalReviewListArguments: Encodable, Sendable {
    /// The daemon's largest `moot_connection_proposals` limit (it clamps larger
    /// values to 500); it applies its default of 50 when none is sent.
    static let limit = 500

    let limit = ProposalReviewListArguments.limit
}
