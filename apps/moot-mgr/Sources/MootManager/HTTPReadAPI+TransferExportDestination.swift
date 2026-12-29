// HTTPReadAPI+TransferExportDestination.swift
//
// Transfer (MOOT_MGR_SPEC §17, feature 9):
// `POST /api/lane/transfer/export-destination` chooses where an export is
// written through `moot_community_transfer_export_destination`. The daemon
// gets the folder's plain bookmark (§17.5, `LanePathBookmark`) and a checked
// file name. The route takes no offered id and leaves `transferOffers` alone.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{"path","fileName"}` (otherwise 400
    /// `invalid_request`), check the file name (otherwise 400
    /// `invalid_file_name`), and turn the path into a bookmark (otherwise 400
    /// `invalid_path`), all with no lane call; then call
    /// `moot_community_transfer_export_destination` once with the bookmark and
    /// file name and answer `TransferDestinationPayload`, through
    /// `laneCommunityResponse`.
    func transferExportDestinationResponse(body: Data) async -> HTTPResponse {
        guard let fields = LaneStringFieldsBody.strings(body, keys: ["path", "fileName"]),
              let path = fields["path"], let fileName = fields["fileName"]
        else { return Self.laneBadRequest("invalid_request") }
        guard LaneFileName.isValid(fileName) else { return Self.laneBadRequest("invalid_file_name") }
        guard let chosen = LanePathBookmark.encoded(forPath: path) else { return Self.laneBadRequest("invalid_path") }
        let arguments = LaneBookmarkFileNameArguments(bookmark: chosen.bookmark, fileName: fileName)
        return await laneCommunityResponse(name: "moot_community_transfer_export_destination", arguments: arguments) {
            data, _ in TransferDestinationPayload(action: "export-destination", state: data)
        }
    }
}
