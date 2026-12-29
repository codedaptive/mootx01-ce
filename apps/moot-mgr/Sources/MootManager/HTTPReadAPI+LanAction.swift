// HTTPReadAPI+LanAction.swift
//
// LAN control (MOOT_MGR_SPEC §17, feature 7): `POST /api/lane/lan/start`,
// `/stop` and `/refresh-eligibility`. One handler serves all three because
// they behave the same: an empty strict body, one call with no arguments, and
// a `LanActionPayload` answer; they differ only in their tool and action name.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{}` (otherwise 400 `invalid_request` with no
    /// lane call); then call `moot_community_lan_<tool>` with no arguments once
    /// and answer `LanActionPayload` for `action`, through
    /// `laneCommunityResponse`. An outcome that does not read is 502
    /// `bad_response`.
    func lanActionResponse(action: String, tool: String, body: Data) async -> HTTPResponse {
        guard LaneStringFieldsBody.strings(body, keys: []) != nil else { return Self.laneBadRequest("invalid_request") }
        return await laneCommunityResponse(name: "moot_community_lan_" + tool, arguments: EmptyLaneArguments()) {
            data, _ in LanActionPayload(action: action, state: data)
        }
    }
}
