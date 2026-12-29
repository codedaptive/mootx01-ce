// HTTPReadAPI+ReviewAction.swift
//
// What the review POST routes (MOOT_MGR_SPEC §17) share: reading a request id,
// the offer check and the one write call every accepted request makes, and the
// apply and reverse routes, which differ only in their tool and action name.
//
// A write acts on the session the latest read offered. `reviewWriteResponse`
// checks the ids against `reviewOffers` and calls `beginWrite` in the same
// actor turn, with no suspension between them: every offer is dropped, a new
// generation starts and a write is in flight before the daemon is called.
// `endWrite` follows the lane call whatever its outcome. A second write needs
// a fresh session read, and a read that overlapped the write records nothing.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// `value` as a lowercased UUID string; nil when it is not a UUID.
    static func reviewID(_ value: String?) -> String? {
        value.flatMap(UUID.init(uuidString:))?.uuidString.lowercased()
    }

    /// Answer `POST /api/lane/review/<action>` for `apply` or `reverse`: read
    /// `body` as exactly `{"actionID","sessionID"}`, each a UUID (otherwise 400
    /// `invalid_request` with no lane call); then answer through
    /// `reviewWriteResponse`, which requires the session's offer to hold the
    /// action, with `ReviewActionOutcomePayload`.
    func reviewActionItemResponse(action: String, body: Data) async -> HTTPResponse {
        let fields = LaneStringFieldsBody.strings(body, keys: ["actionID", "sessionID"])
        guard let actionID = Self.reviewID(fields?["actionID"]), let sessionID = Self.reviewID(fields?["sessionID"])
        else { return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8)) }
        return await reviewWriteResponse(tool: action, sessionID: sessionID, accepts: { $0.offersAction(actionID) },
                                         arguments: ReviewActionArguments(actionID: actionID, sessionID: sessionID)) {
            ReviewActionOutcomePayload(action: action, sessionId: sessionID, actionId: actionID, groupId: nil,
                                       choiceId: nil, state: $0)
        }
    }

    /// Answer one review write. Unless `reviewOffers` holds an offer for
    /// `sessionID` that `accepts` passes, 400 `invalid_request` with no lane
    /// call. Otherwise, in the same actor turn as that check, `beginWrite`;
    /// then call `moot_community_review_<tool>` with `arguments` once and answer
    /// `payload`'s value for the reply's state, through `laneCommunityResponse`
    /// (a state `payload` refuses is 502 `bad_response`); then `endWrite`,
    /// whatever the answer.
    func reviewWriteResponse<Payload: Encodable>(tool: String, sessionID: String, accepts: (ReviewOffer) -> Bool,
                                                 arguments: some Encodable & Sendable,
                                                 payload: (Data) -> Payload?) async -> HTTPResponse {
        guard let offer = reviewOffers.offer(forSession: sessionID), accepts(offer)
        else { return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8)) }
        reviewOffers.beginWrite()
        let response = await laneCommunityResponse(name: "moot_community_review_" + tool, arguments: arguments) {
            data, _ in payload(data)
        }
        reviewOffers.endWrite()
        return response
    }
}
