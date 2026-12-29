// HTTPReadAPI+LanStatus.swift
//
// LAN control (MOOT_MGR_SPEC §17, feature 7): `GET /api/lane/lan` reads the
// LAN server's state through `moot_community_lan_status`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Call `moot_community_lan_status` with no arguments once and answer
    /// `LanStatusPayload`, through `laneCommunityResponse`. A status that does
    /// not read is 502 `bad_response`.
    func lanStatusResponse() async -> HTTPResponse {
        await laneCommunityResponse(name: "moot_community_lan_status", arguments: EmptyLaneArguments()) { data, _ in
            LanStatusPayload(state: data)
        }
    }
}
