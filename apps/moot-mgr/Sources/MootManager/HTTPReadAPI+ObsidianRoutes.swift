// HTTPReadAPI+ObsidianRoutes.swift
//
// The Obsidian sync routes under `/api/lane/obsidian` (MOOT_MGR_SPEC §17,
// feature 8), dispatched from `laneRoute(_:)` after its token check. A known
// Obsidian path asked with the wrong method, and any unknown path, falls back
// to `laneRoute(_:)`, which answers 405 or 404 from `laneRoutePaths`. Obsidian
// takes no ids, so no route here checks an offer.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer one of the six Obsidian sync routes; nil for any other method
    /// and path.
    func obsidianRoute(_ request: HTTPRequest) async -> HTTPResponse? {
        switch (request.method, request.path) {
        case ("GET", "/api/lane/obsidian"):
            await obsidianStatusResponse()
        case ("GET", "/api/lane/obsidian/authorization"):
            await obsidianAuthorizationResponse()
        case ("POST", "/api/lane/obsidian/select-vault"):
            await obsidianSelectVaultResponse(body: request.body)
        case ("POST", "/api/lane/obsidian/enable"):
            await obsidianActionResponse(action: "enable", body: request.body)
        case ("POST", "/api/lane/obsidian/disable"):
            await obsidianActionResponse(action: "disable", body: request.body)
        case ("POST", "/api/lane/obsidian/retry"):
            await obsidianActionResponse(action: "retry", body: request.body)
        default:
            nil
        }
    }
}
