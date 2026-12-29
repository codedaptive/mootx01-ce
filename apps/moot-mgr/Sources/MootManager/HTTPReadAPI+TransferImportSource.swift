// HTTPReadAPI+TransferImportSource.swift
//
// Transfer (MOOT_MGR_SPEC §17, feature 9):
// `POST /api/lane/transfer/import-source` chooses the file to import through
// `moot_community_transfer_import_source`. The page sends a typed path; the
// daemon gets only its plain bookmark and display name (§17.5,
// `LanePathBookmark`). The route takes no offered id and leaves
// `transferOffers` alone.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{"path"}` (otherwise 400 `invalid_request`), and
    /// turn the path into a bookmark (otherwise 400 `invalid_path`), both with
    /// no lane call; then call `moot_community_transfer_import_source` once
    /// with the bookmark and display name and answer `TransferSourcePayload`,
    /// through `laneCommunityResponse`.
    func transferImportSourceResponse(body: Data) async -> HTTPResponse {
        guard let path = LaneStringFieldsBody.strings(body, keys: ["path"])?["path"]
        else { return Self.laneBadRequest("invalid_request") }
        guard let chosen = LanePathBookmark.encoded(forPath: path) else { return Self.laneBadRequest("invalid_path") }
        let arguments = LaneBookmarkDisplayNameArguments(bookmark: chosen.bookmark, displayName: chosen.displayName)
        return await laneCommunityResponse(name: "moot_community_transfer_import_source", arguments: arguments) {
            data, _ in TransferSourcePayload(action: "import-source", state: data)
        }
    }
}
