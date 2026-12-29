// HTTPReadAPI+FactReview.swift
//
// Feature 13, Fact review (MOOT_MGR_SPEC §17.3): `POST /api/lane/facts/review`
// accepts or declines one provisional fact through `moot_review_fact`. The page
// sends one request per fact; there is no batch route.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as a `LaneReviewRequest` with decision `accept` or `decline`
    /// (any other body is 400 `invalid_request` with no lane call), call
    /// `moot_review_fact` once, and answer `FactReviewOutcomePayload`, through
    /// `laneToolResponse`. A successful result's outcome is the request's id and
    /// decision; nothing the reply echoes is read (R-370).
    func factReviewResponse(body: Data) async -> HTTPResponse {
        guard let request = LaneReviewRequest(body: body, decisions: ["accept", "decline"]) else {
            return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8))
        }
        return await laneToolResponse(name: "moot_review_fact",
                                      arguments: FactReviewArguments(factID: request.id, decision: request.decision),
                                      payload: { _, _ in FactReviewOutcomePayload(request: request) })
    }
}
