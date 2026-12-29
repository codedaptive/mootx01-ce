// HTTPReadAPI+ProposalReview.swift
//
// Feature 14, Proposal review (MOOT_MGR_SPEC §17.3): `POST /api/lane/proposals/review`
// accepts or rejects one proposed tunnel through `moot_review_tunnel`. The page
// sends one request per tunnel; there is no batch route.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as a `LaneReviewRequest` with decision `accept` or `reject`
    /// (any other body is 400 `invalid_request` with no lane call), call
    /// `moot_review_tunnel` once, and answer `TunnelReviewOutcomePayload`,
    /// through `laneToolResponse`. A successful result's outcome is the request's
    /// id and decision; no field of the reply is read (R-370).
    func proposalReviewResponse(body: Data) async -> HTTPResponse {
        guard let request = LaneReviewRequest(body: body, decisions: ["accept", "reject"]) else {
            return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8))
        }
        return await laneToolResponse(name: "moot_review_tunnel",
                                      arguments: TunnelReviewArguments(tunnelID: request.id, decision: request.decision),
                                      payload: { _, _ in TunnelReviewOutcomePayload(request: request) })
    }
}
