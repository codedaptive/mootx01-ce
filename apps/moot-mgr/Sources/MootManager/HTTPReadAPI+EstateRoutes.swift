// HTTPReadAPI+EstateRoutes.swift
//
// The estate setup routes under `/api/lane/estate` (MOOT_MGR_SPEC §17,
// feature 2), dispatched from `laneRoute(_:)` after its token check. A known
// estate path asked with the wrong method, and any unknown path, falls back to
// `laneRoute(_:)`, which answers 405 or 404 from `laneRoutePaths`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer one of the six estate setup routes; nil for any other method and
    /// path.
    func estateRoute(_ request: HTTPRequest) async -> HTTPResponse? {
        switch (request.method, request.path) {
        case ("GET", "/api/lane/estate"):
            await estateInspectResponse()
        case ("POST", "/api/lane/estate/create"):
            await estateCreateResponse(body: request.body)
        case ("POST", "/api/lane/estate/open"):
            await estateOpenResponse(body: request.body)
        case ("POST", "/api/lane/estate/migrate"):
            await estateMigrateResponse(body: request.body)
        case ("POST", "/api/lane/estate/recover"):
            await estateRecoverResponse(body: request.body)
        case ("POST", "/api/lane/estate/cancel"):
            await estateCancelResponse(body: request.body)
        default:
            nil
        }
    }
}
