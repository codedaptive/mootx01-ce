// HTTPReadAPI+TransferWrite.swift
//
// What the transfer writes (MOOT_MGR_SPEC §17, feature 9: import and export
// execute, job cancel) share: an offered-id check and one
// `moot_community_transfer_*` call.
//
// A write acts on an id the latest read offered. `transferWriteResponse`
// checks the id against `transferOffers` and calls `beginWrite` in the same
// actor turn, with no suspension between them: every offer is dropped, a new
// generation starts and a write is in flight before the daemon is called.
// `endWrite` follows the lane call whatever its outcome, and records as the
// job offer the ids the write's own reply offered (none when it did not read),
// only when no later write began.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer one transfer write. Unless `transferOffers` offers `id` under
    /// `key`, 400 `invalid_request` with no lane call. Otherwise, in the same
    /// actor turn as that check, `beginWrite`; then call
    /// `moot_community_transfer_<tool>` with `arguments` once and answer the
    /// payload `payload` builds from the reply's state, through
    /// `laneCommunityResponse` (a state `payload` refuses is 502
    /// `bad_response`); then `endWrite`, recording the job ids `payload`
    /// offered, or none.
    func transferWriteResponse<Payload: Encodable>(tool: String, offered key: TransferOfferKey, id: String,
                                                   arguments: some Encodable & Sendable,
                                                   payload: (Data) -> (Payload, Set<String>)?) async -> HTTPResponse {
        guard transferOffers.offers(key, id) else { return Self.laneBadRequest("invalid_request") }
        let startedAt = transferOffers.beginWrite()
        var offered: Set<String> = []
        let response = await laneCommunityResponse(name: "moot_community_transfer_" + tool, arguments: arguments) {
            data, _ -> Payload? in
            guard let written = payload(data) else { return nil }
            offered = written.1
            return written.0
        }
        transferOffers.endWrite(recording: .job, ids: offered, startedAt: startedAt)
        return response
    }
}
