// HTTPReadAPI+ReviewSession.swift
//
// The review center (MOOT_MGR_SPEC §17): `GET /api/lane/review/session?kind=`
// reads one review session through `moot_community_review_session`. The
// session read is what the review POST routes act on, so a session that reads
// becomes its kind's offer in `reviewOffers`, unless a review write was in
// flight when the read started or has begun since (`ReviewOfferBook.readStart`).

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `kind` from `query`: exactly `morning`, `endOfDay` or `weekly`, else
    /// 400 `invalid_request` with no lane call. Then take the read's generation
    /// (`readStart`), call `moot_community_review_session` once and answer
    /// `ReviewSessionOutcomePayload`, through `laneCommunityResponse`. A session
    /// is recorded as `kind`'s offer and a blocked outcome clears it. A reply
    /// that does not read (a failed call, a refusal, an undecodable reply, a
    /// session of another kind) is a 502 and clears `kind`'s offer. Record and
    /// clear use that generation, so neither acts if a write overlapped the read.
    func reviewSessionResponse(query: String) async -> HTTPResponse {
        guard let kind = Self.queryValue("kind", in: query), ReviewKindArguments.kinds.contains(kind)
        else { return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8)) }
        let readAt = reviewOffers.readStart()
        var settled = false
        let response = await laneCommunityResponse(name: "moot_community_review_session",
                                                   arguments: ReviewKindArguments(kind: kind)) { data, _ -> ReviewSessionOutcomePayload? in
            guard let outcome = ReviewSessionOutcomePayload(state: data) else { return nil }
            guard let session = outcome.session else {
                reviewOffers.clear(kind: kind, readAt: readAt)
                settled = true
                return outcome
            }
            guard session.kind == kind else { return nil }
            reviewOffers.record(kind: kind, session: session, readAt: readAt)
            settled = true
            return outcome
        }
        if !settled { reviewOffers.clear(kind: kind, readAt: readAt) }
        return response
    }
}
