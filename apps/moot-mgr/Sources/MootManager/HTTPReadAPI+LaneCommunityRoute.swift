// HTTPReadAPI+LaneCommunityRoute.swift
//
// The answer path of the routes under `/api/lane/` that call a Community contract tool (the estate
// setup, Review Center, LAN control, Obsidian sync and transfer routes). A Community tool is a `tools/call`
// with only its name and arguments, no provider tuple (MOOTX01_APP_INTERFACE
// §2), and its state is the result's whole `structuredContent`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Call Community tool `name` with `arguments` once, as a
    /// `LaneCommunityCall`, read the result with `LaneToolResult.readCommunity`,
    /// and answer as `laneResponse` does: a failed call through
    /// `laneCallFailureResponse`, an unreadable result or a refused payload 502
    /// `bad_response`, a refusal 502 with its code only, otherwise 200.
    func laneCommunityResponse<Payload: Encodable>(
        name: String,
        arguments: some Encodable & Sendable,
        payload: (Data, String) -> Payload?
    ) async -> HTTPResponse {
        await laneResponse(params: LaneCommunityCall(name: name, arguments: arguments),
                           read: LaneToolResult.readCommunity, payload: payload)
    }
}
