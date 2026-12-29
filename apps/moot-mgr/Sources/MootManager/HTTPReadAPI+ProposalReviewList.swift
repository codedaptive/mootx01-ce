// HTTPReadAPI+ProposalReviewList.swift
//
// Feature 14, Proposal review (MOOT_MGR_SPEC §17.3): `GET /api/lane/proposals`
// lists the proposed connections through `moot_connection_proposals`.

import LoopbackHTTP

extension HTTPReadAPI {
    /// Call `moot_connection_proposals` with `ProposalReviewListArguments` and
    /// answer `ProposalReviewListPayload`, through `laneToolResponse`.
    func proposalReviewListResponse() async -> HTTPResponse {
        await laneToolResponse(name: "moot_connection_proposals", arguments: ProposalReviewListArguments(),
                               payload: ProposalReviewListPayload.init(data:reply:))
    }
}
