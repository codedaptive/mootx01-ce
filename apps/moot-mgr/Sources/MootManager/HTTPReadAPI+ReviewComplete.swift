// HTTPReadAPI+ReviewComplete.swift
//
// The review center (MOOT_MGR_SPEC §17): `POST /api/lane/review/complete`
// completes one review session through `moot_community_review_complete`. The
// route accepts only a session the latest read offered.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{"sessionID"}`, a UUID (otherwise 400
    /// `invalid_request` with no lane call); then answer through
    /// `reviewWriteResponse`, which requires `reviewOffers` to hold an offer for
    /// that session, with `ReviewCompleteOutcomePayload`.
    func reviewCompleteResponse(body: Data) async -> HTTPResponse {
        guard let sessionID = Self.reviewID(LaneSingleFieldBody.string(body, key: "sessionID"))
        else { return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8)) }
        return await reviewWriteResponse(tool: "complete", sessionID: sessionID, accepts: { _ in true },
                                         arguments: ReviewSessionIDArguments(sessionID: sessionID)) {
            ReviewCompleteOutcomePayload(sessionId: sessionID, state: $0)
        }
    }
}
