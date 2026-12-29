// HTTPReadAPI+ReviewResolveDuplicate.swift
//
// The review center (MOOT_MGR_SPEC §17): `POST /api/lane/review/resolve-duplicate`
// resolves one duplicate group with one of its choices through
// `moot_community_review_resolve_duplicate`. A resolution may retire records,
// so the route accepts only a choice the latest session read offered in that
// group.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{"groupID","choiceID","sessionID"}`, each a UUID
    /// (otherwise 400 `invalid_request` with no lane call); then answer through
    /// `reviewWriteResponse`, which requires the session's offer to hold that
    /// choice in that group, with `ReviewActionOutcomePayload` for
    /// `resolveDuplicate`.
    func reviewResolveDuplicateResponse(body: Data) async -> HTTPResponse {
        let fields = LaneStringFieldsBody.strings(body, keys: ["groupID", "choiceID", "sessionID"])
        guard let groupID = Self.reviewID(fields?["groupID"]), let choiceID = Self.reviewID(fields?["choiceID"]),
              let sessionID = Self.reviewID(fields?["sessionID"])
        else { return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8)) }
        let arguments = ReviewDuplicateArguments(groupID: groupID, choiceID: choiceID, sessionID: sessionID)
        return await reviewWriteResponse(tool: "resolve_duplicate", sessionID: sessionID,
                                         accepts: { $0.offersChoice(choiceID, inGroup: groupID) },
                                         arguments: arguments) {
            ReviewActionOutcomePayload(action: "resolveDuplicate", sessionId: sessionID, actionId: nil,
                                       groupId: groupID, choiceId: choiceID, state: $0)
        }
    }
}
