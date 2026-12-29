// HTTPReadAPI+ObsidianSelectVault.swift
//
// Obsidian sync (MOOT_MGR_SPEC §17, feature 8):
// `POST /api/lane/obsidian/select-vault` chooses the vault through
// `moot_community_obsidian_select_vault`. The page sends a typed path; the
// daemon gets only its plain bookmark and display name (§17.5,
// `LanePathBookmark`), and the path is never echoed.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{"path"}` (otherwise 400 `invalid_request`), and
    /// turn the path into a bookmark (otherwise 400 `invalid_path`), both with
    /// no lane call; then call `moot_community_obsidian_select_vault` once with
    /// the bookmark and display name and answer `ObsidianActionPayload`,
    /// through `laneCommunityResponse`.
    func obsidianSelectVaultResponse(body: Data) async -> HTTPResponse {
        guard let path = LaneStringFieldsBody.strings(body, keys: ["path"])?["path"]
        else { return Self.laneBadRequest("invalid_request") }
        guard let chosen = LanePathBookmark.encoded(forPath: path) else { return Self.laneBadRequest("invalid_path") }
        let arguments = LaneBookmarkDisplayNameArguments(bookmark: chosen.bookmark, displayName: chosen.displayName)
        return await laneCommunityResponse(name: "moot_community_obsidian_select_vault", arguments: arguments) {
            data, _ in ObsidianActionPayload(action: "select-vault", state: data)
        }
    }
}
