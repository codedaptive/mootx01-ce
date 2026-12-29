// HTTPReadAPI+LanPolicy.swift
//
// LAN control (MOOT_MGR_SPEC §17, feature 7): `GET /api/lane/lan/policy` reads
// the LAN sharing policy's counts through `moot_community_lan_policy`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Call `moot_community_lan_policy` with no arguments once and answer
    /// `LanPolicyPayload`, through `laneCommunityResponse`. A policy that does
    /// not read is 502 `bad_response`.
    func lanPolicyResponse() async -> HTTPResponse {
        await laneCommunityResponse(name: "moot_community_lan_policy", arguments: EmptyLaneArguments()) { data, _ in
            LanPolicyPayload(state: data)
        }
    }
}
