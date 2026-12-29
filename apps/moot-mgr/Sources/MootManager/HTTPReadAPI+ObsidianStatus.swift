// HTTPReadAPI+ObsidianStatus.swift
//
// Obsidian sync (MOOT_MGR_SPEC §17, feature 8): `GET /api/lane/obsidian` reads
// the sync service's state through `moot_community_obsidian_status`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Call `moot_community_obsidian_status` with no arguments once and answer
    /// `ObsidianStatusPayload`, through `laneCommunityResponse`. A status that
    /// does not read is 502 `bad_response`.
    func obsidianStatusResponse() async -> HTTPResponse {
        await laneCommunityResponse(name: "moot_community_obsidian_status", arguments: EmptyLaneArguments()) {
            data, _ in ObsidianStatusPayload(state: data)
        }
    }
}
