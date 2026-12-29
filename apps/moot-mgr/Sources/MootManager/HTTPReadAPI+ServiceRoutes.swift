// HTTPReadAPI+ServiceRoutes.swift
//
// The daemon service routes under `/api/lane/service` (MOOT_MGR_SPEC §17.4;
// under §17.1's `/api/lane/` prefix and its gate), dispatched from
// `laneRoute(_:)` after its token check. They call launchctl through
// `daemonService`, not the daemon's manager lane. A known service path asked
// with the wrong method, and any unknown path, falls back to `laneRoute(_:)`,
// which answers 405 or 404 from `laneRoutePaths`.
//
// A failure answers `{"error":"<code>"}` with one of moot-mgr's own codes
// (`DaemonServiceFailure`); nothing launchctl printed, and nothing from the
// request, reaches a response, an argument or a log.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer one of the three service routes; nil for any other method and
    /// path.
    func serviceRoute(_ request: HTTPRequest) async -> HTTPResponse? {
        switch (request.method, request.path) {
        case ("GET", "/api/lane/service"):
            await serviceStateResponse()
        case ("POST", "/api/lane/service/start"):
            await serviceStartResponse(body: request.body)
        case ("POST", "/api/lane/service/stop"):
            await serviceStopResponse(body: request.body)
        default:
            nil
        }
    }

    /// `GET /api/lane/service`: 200 `DaemonServiceStatePayload`, or the failure
    /// (a payload that does not encode is 502 `bad_response`, as on the lane routes).
    func serviceStateResponse() async -> HTTPResponse {
        switch await daemonService.state() {
        case let .success(status):
            guard let body = try? APIJSON.encode(DaemonServiceStatePayload(status: status)) else {
                return .json(status: 502, body: Data(#"{"error":"bad_response"}"#.utf8))
            }
            return .json(status: 200, body: body)
        case let .failure(failure):
            return Self.serviceFailureResponse(failure)
        }
    }

    /// `POST /api/lane/service/start` with exactly `{}` (otherwise 400
    /// `invalid_request` and no launchctl call): 200 `{"action":"start"}`, or
    /// the failure.
    func serviceStartResponse(body: Data) async -> HTTPResponse {
        guard LaneStringFieldsBody.strings(body, keys: []) != nil else { return Self.laneBadRequest("invalid_request") }
        return Self.serviceActionResponse(action: "start", failure: await daemonService.start())
    }

    /// `POST /api/lane/service/stop` with exactly `{}` (otherwise 400
    /// `invalid_request` and no launchctl call): 200 `{"action":"stop"}`, or
    /// the failure.
    func serviceStopResponse(body: Data) async -> HTTPResponse {
        guard LaneStringFieldsBody.strings(body, keys: []) != nil else { return Self.laneBadRequest("invalid_request") }
        return Self.serviceActionResponse(action: "stop", failure: await daemonService.stop())
    }

    /// 200 `{"action":"<action>"}` when `failure` is nil, else the failure.
    /// `action` is one of the two fixed route names.
    private static func serviceActionResponse(action: String, failure: DaemonServiceFailure?) -> HTTPResponse {
        guard let failure else { return .json(status: 200, body: Data("{\"action\":\"\(action)\"}".utf8)) }
        return serviceFailureResponse(failure)
    }

    /// The failure's status with `{"error":"<code>"}`.
    private static func serviceFailureResponse(_ failure: DaemonServiceFailure) -> HTTPResponse {
        .json(status: failure.httpStatus, body: Data("{\"error\":\"\(failure.code)\"}".utf8))
    }
}
