// HTTPReadAPI+LaneToolRoute.swift
//
// The answer path every tool route under `/api/lane/` shares: one `tools/call`
// on the manager lane, its result read as `LaneToolResult`, and the route's
// payload built from the tool's data. `laneToolResponse` sends a first-party
// tool's call; `laneCommunityResponse` (HTTPReadAPI+LaneCommunityRoute.swift)
// sends a Community tool's. Both answer through `laneResponse`.
//
// A refusal's message never leaves moot-mgr: only its code is answered. Nothing
// here logs a request, a reply or a token.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Call first-party tool `name` with `arguments` once, as a `LaneToolCall`,
    /// read the result with `LaneToolResult.read`, and answer as `laneResponse`
    /// does.
    func laneToolResponse<Payload: Encodable>(
        name: String,
        arguments: some Encodable & Sendable,
        payload: (Data, String) -> Payload?
    ) async -> HTTPResponse {
        await laneResponse(params: LaneToolCall(name: name, arguments: arguments), read: LaneToolResult.read,
                           payload: payload)
    }

    /// Send one `tools/call` with `params`, read its result with `read`, and
    /// answer:
    /// - a failed call: `laneCallFailureResponse` (502);
    /// - a result that does not read, or data `payload` refuses: 502 `bad_response`;
    /// - an `isError` result: 502 `{"error":"tool_refused","refusal":code}`;
    /// - otherwise 200 with the payload, encoded by `APIJSON`.
    func laneResponse<Payload: Encodable>(
        params: some Encodable & Sendable,
        read: (Data) -> LaneToolResult?,
        payload: (Data, String) -> Payload?
    ) async -> HTTPResponse {
        let result: Data
        switch await laneClient.call(method: "tools/call", params: params) {
        case let .success(text): result = text
        case let .failure(error): return Self.laneCallFailureResponse(error)
        }
        switch read(result) {
        case let .ok(data, reply):
            guard let built = payload(data, reply), let body = try? APIJSON.encode(built) else { break }
            return .json(status: 200, body: body)
        case let .refused(code):
            guard let body = try? APIJSON.encode(["error": "tool_refused", "refusal": code]) else { break }
            return .json(status: 502, body: body)
        case nil:
            break
        }
        return .json(status: 502, body: Data(#"{"error":"bad_response"}"#.utf8))
    }
}
