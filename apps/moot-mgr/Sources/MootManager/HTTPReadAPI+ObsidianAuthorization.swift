// HTTPReadAPI+ObsidianAuthorization.swift
//
// Obsidian sync (MOOT_MGR_SPEC §17, feature 8):
// `GET /api/lane/obsidian/authorization` reads the vault authorization through
// `moot_community_obsidian_authorization`. The vault's path never reaches the
// page (`ObsidianAuthorizationPayload` does not read `vaultURL`).

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Call `moot_community_obsidian_authorization` with no arguments once and
    /// answer `ObsidianAuthorizationPayload`, through `laneCommunityResponse`.
    /// An authorization that does not read is 502 `bad_response`.
    func obsidianAuthorizationResponse() async -> HTTPResponse {
        await laneCommunityResponse(name: "moot_community_obsidian_authorization", arguments: EmptyLaneArguments()) {
            data, _ in ObsidianAuthorizationPayload(state: data)
        }
    }
}
