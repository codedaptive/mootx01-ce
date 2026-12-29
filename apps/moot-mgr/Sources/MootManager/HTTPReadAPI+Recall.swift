// HTTPReadAPI+Recall.swift
//
// Feature 4, Recall (MOOT_MGR_SPEC §17): `GET /api/lane/recall?q=` searches the
// lane session's estate, the daemon's default, through `moot_memory_search`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer a recall. `q` is required: missing, blank, or over 1000 characters
    /// is 400 `invalid_request` with no lane call. Every other query key, an
    /// `estate` included, is ignored. The answer is `RecallPayload`, through
    /// `laneToolResponse`.
    func recallResponse(query: String) async -> HTTPResponse {
        guard let q = Self.queryValue("q", in: query),
              !q.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, q.count <= 1000
        else { return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8)) }
        return await laneToolResponse(name: "moot_memory_search", arguments: RecallArguments(query: q),
                                      payload: RecallPayload.init(data:reply:))
    }
}
