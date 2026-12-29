// HTTPReadAPI+LanRoutes.swift
//
// The LAN control routes under `/api/lane/lan` (MOOT_MGR_SPEC §17, feature 7),
// dispatched from `laneRoute(_:)` after its token check. A known LAN path
// asked with the wrong method, and any unknown path, falls back to
// `laneRoute(_:)`, which answers 405 or 404 from `laneRoutePaths`. LAN takes
// no ids, so no route here checks an offer.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer one of the five LAN control routes; nil for any other method and
    /// path.
    func lanRoute(_ request: HTTPRequest) async -> HTTPResponse? {
        switch (request.method, request.path) {
        case ("GET", "/api/lane/lan"):
            await lanStatusResponse()
        case ("GET", "/api/lane/lan/policy"):
            await lanPolicyResponse()
        case ("POST", "/api/lane/lan/start"):
            await lanActionResponse(action: "start", tool: "start", body: request.body)
        case ("POST", "/api/lane/lan/stop"):
            await lanActionResponse(action: "stop", tool: "stop", body: request.body)
        case ("POST", "/api/lane/lan/refresh-eligibility"):
            await lanActionResponse(action: "refresh-eligibility", tool: "refresh_eligibility", body: request.body)
        default:
            nil
        }
    }
}
