// HTTPReadAPI+ObsidianAction.swift
//
// Obsidian sync (MOOT_MGR_SPEC §17, feature 8): `POST /api/lane/obsidian/enable`,
// `/disable` and `/retry`. One handler serves all three because they behave
// the same: an empty strict body, one call with no arguments, and an
// `ObsidianActionPayload` answer; they differ only in their action name, which
// is also their tool's suffix.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{}` (otherwise 400 `invalid_request` with no
    /// lane call); then call `moot_community_obsidian_<action>` with no
    /// arguments once and answer `ObsidianActionPayload` for `action`, through
    /// `laneCommunityResponse`. An outcome that does not read is 502
    /// `bad_response`.
    func obsidianActionResponse(action: String, body: Data) async -> HTTPResponse {
        guard LaneStringFieldsBody.strings(body, keys: []) != nil else { return Self.laneBadRequest("invalid_request") }
        return await laneCommunityResponse(name: "moot_community_obsidian_" + action, arguments: EmptyLaneArguments()) {
            data, _ in ObsidianActionPayload(action: action, state: data)
        }
    }
}
