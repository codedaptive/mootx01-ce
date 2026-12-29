// HTTPReadAPI+ReviewRoutes.swift
//
// The review center routes under `/api/lane/review` (MOOT_MGR_SPEC §17),
// dispatched from `laneRoute(_:)` after its token check. A known review path
// asked with the wrong method, and any unknown path, falls back to
// `laneRoute(_:)`, which answers 405 or 404 from `laneRoutePaths`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer one of the six review center routes; nil for any other method and
    /// path.
    func reviewRoute(_ request: HTTPRequest) async -> HTTPResponse? {
        switch (request.method, request.path) {
        case ("GET", "/api/lane/review"):
            await reviewDashboardResponse()
        case ("GET", "/api/lane/review/session"):
            await reviewSessionResponse(query: request.query)
        case ("POST", "/api/lane/review/apply"):
            await reviewActionItemResponse(action: "apply", body: request.body)
        case ("POST", "/api/lane/review/reverse"):
            await reviewActionItemResponse(action: "reverse", body: request.body)
        case ("POST", "/api/lane/review/resolve-duplicate"):
            await reviewResolveDuplicateResponse(body: request.body)
        case ("POST", "/api/lane/review/complete"):
            await reviewCompleteResponse(body: request.body)
        default:
            nil
        }
    }
}
