// HTTPReadAPI+LaneRoutes.swift
//
// The gated feature routes under `/api/lane/` (MOOT_MGR_SPEC §17): each reaches
// the daemon through one manager-lane method call, except the service routes,
// which call launchctl through `daemonService` and never the daemon.
//
// The gate: `serve(_:)` has already run the Host, Origin and body checks. Every
// request under the prefix, whatever its method, must then carry the control
// token as a Bearer; without it the answer is 401 and the lane is not called.
// The exact `GET /api/lane` is a different, ungated route and never comes here.
//
// Adding a route: add its path to `laneRoutePaths` and one case to the switch in `laneRoute(_:)`, or to
// its family's dispatcher: `estateRoute(_:)`, `reviewRoute(_:)`, `lanRoute(_:)`, `obsidianRoute(_:)`,
// `transferRoute(_:)` or `serviceRoute(_:)`, each in its own HTTPReadAPI+<Family>Routes.swift (estate
// setup, review center, LAN control, Obsidian sync, transfer, daemon service). A route that changes
// state on the daemon or its service is a POST. A
// first-party tool route answers through `laneToolResponse`
// (HTTPReadAPI+LaneToolRoute.swift), a Community tool route through
// `laneCommunityResponse` (HTTPReadAPI+LaneCommunityRoute.swift); a failed lane
// call answers through `laneCallFailureResponse` (HTTPReadAPI+LaneCallFailure.swift).
//
// Nothing here logs a token, a typed path, a request body or a reply body.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// The path prefix of the gated feature routes.
    static let laneRoutePrefix = "/api/lane/"

    /// Every feature route's path: a known path asked with the wrong method is
    /// 405, any other path under the prefix 404.
    private static let laneRoutePaths: Set<String> = [
        "/api/lane/hosted-estates", "/api/lane/recall", "/api/lane/contradictions", "/api/lane/facts",
        "/api/lane/facts/review", "/api/lane/proposals", "/api/lane/proposals/review", "/api/lane/estate",
        "/api/lane/estate/create", "/api/lane/estate/open", "/api/lane/estate/migrate", "/api/lane/estate/recover",
        "/api/lane/estate/cancel", "/api/lane/review", "/api/lane/review/session", "/api/lane/review/apply",
        "/api/lane/review/reverse", "/api/lane/review/resolve-duplicate", "/api/lane/review/complete",
        "/api/lane/lan", "/api/lane/lan/policy", "/api/lane/lan/start", "/api/lane/lan/stop",
        "/api/lane/lan/refresh-eligibility", "/api/lane/obsidian", "/api/lane/obsidian/authorization",
        "/api/lane/obsidian/select-vault", "/api/lane/obsidian/enable", "/api/lane/obsidian/disable",
        "/api/lane/obsidian/retry", "/api/lane/transfer/import-source", "/api/lane/transfer/import-plan",
        "/api/lane/transfer/import-execute", "/api/lane/transfer/export-destination",
        "/api/lane/transfer/export-scopes", "/api/lane/transfer/export-plan", "/api/lane/transfer/export-execute",
        "/api/lane/transfer/job", "/api/lane/transfer/job-cancel", "/api/lane/service",
        "/api/lane/service/start", "/api/lane/service/stop",
    ]

    /// Route one request under `laneRoutePrefix`: the control token first, then
    /// the feature route.
    func laneRoute(_ request: HTTPRequest) async -> HTTPResponse {
        guard isAuthorized(request.bearerToken) else {
            return .json(status: 401, body: Data(#"{"error":"unauthorized"}"#.utf8))
        }
        if request.path.hasPrefix("/api/lane/estate"), let answer = await estateRoute(request) { return answer }
        if request.path.hasPrefix("/api/lane/review"), let answer = await reviewRoute(request) { return answer }
        if request.path.hasPrefix("/api/lane/lan"), let answer = await lanRoute(request) { return answer }
        if request.path.hasPrefix("/api/lane/obsidian"), let answer = await obsidianRoute(request) { return answer }
        if request.path.hasPrefix("/api/lane/transfer"), let answer = await transferRoute(request) { return answer }
        if let answer = await serviceRoute(request) { return answer }
        switch (request.method, request.path) {
        case ("GET", "/api/lane/hosted-estates"):
            return await hostedEstatesResponse()
        case ("GET", "/api/lane/recall"):
            return await recallResponse(query: request.query)
        case ("GET", "/api/lane/contradictions"):
            return await contradictionsResponse()
        case ("GET", "/api/lane/facts"):
            return await factReviewListResponse()
        case ("POST", "/api/lane/facts/review"):
            return await factReviewResponse(body: request.body)
        case ("GET", "/api/lane/proposals"):
            return await proposalReviewListResponse()
        case ("POST", "/api/lane/proposals/review"):
            return await proposalReviewResponse(body: request.body)
        case (_, let path) where Self.laneRoutePaths.contains(path):
            return .json(status: 405, body: Data(#"{"error":"method_not_allowed"}"#.utf8))
        default:
            return .json(status: 404, body: Data(#"{"error":"not_found"}"#.utf8))
        }
    }
}
