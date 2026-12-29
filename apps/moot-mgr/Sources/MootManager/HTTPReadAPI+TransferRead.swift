// HTTPReadAPI+TransferRead.swift
//
// What the transfer reads (MOOT_MGR_SPEC §17, feature 9: the import and export
// plans, the export scopes and the job status) share: one
// `moot_community_transfer_*` call whose reply becomes its key's offer in
// `transferOffers`.
//
// A read takes its generation (`readStart`) before the call. After the call,
// whatever the answer, it records under its key the ids its payload offered:
// none when the reply did not read (a failed call, a refusal, an undecodable
// reply) or its outcome offers nothing, so a read that does not read clears
// the earlier offer. The record keeps the in-flight rule, so a read that
// overlapped a write records and clears nothing.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Take `transferOffers.readStart()`, call `moot_community_transfer_<tool>`
    /// with `arguments` once and answer the payload `payload` builds from the
    /// reply's state, through `laneCommunityResponse` (a state `payload`
    /// refuses is 502 `bad_response`); then record under `key` the ids
    /// `payload` offered with it, or none.
    func transferReadResponse<Payload: Encodable>(tool: String, key: TransferOfferKey,
                                                  arguments: some Encodable & Sendable,
                                                  payload: (Data) -> (Payload, Set<String>)?) async -> HTTPResponse {
        let readAt = transferOffers.readStart()
        var offered: Set<String> = []
        let response = await laneCommunityResponse(name: "moot_community_transfer_" + tool, arguments: arguments) {
            data, _ -> Payload? in
            guard let read = payload(data) else { return nil }
            offered = read.1
            return read.0
        }
        transferOffers.record(key, ids: offered, readAt: readAt)
        return response
    }
}
