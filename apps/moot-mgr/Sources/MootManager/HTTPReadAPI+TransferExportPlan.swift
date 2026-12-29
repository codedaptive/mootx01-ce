// HTTPReadAPI+TransferExportPlan.swift
//
// Transfer (MOOT_MGR_SPEC §17, feature 9): `POST /api/lane/transfer/export-plan`
// plans an export of an offered scope to a typed folder and file name through
// `moot_community_transfer_export_plan`. It is a read: a plan that may run
// becomes the export plan offer `export-execute` takes.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Check, in this order and with no lane call: `body` is exactly
    /// `{"path","fileName","scopeToken"}` (else 400 `invalid_request`), the
    /// file name is valid (else 400 `invalid_file_name`), the latest export
    /// scopes read offered the scope token (else 400 `invalid_request`), and
    /// the path becomes a bookmark (else 400 `invalid_path`). Then answer
    /// through `transferReadResponse`: one call with the bookmark, file name
    /// and scope token, `TransferPlanPayload`, and the plan's token as the
    /// export plan offer when it was planned and is permitted to run.
    func transferExportPlanResponse(body: Data) async -> HTTPResponse {
        guard let fields = LaneStringFieldsBody.strings(body, keys: ["path", "fileName", "scopeToken"]),
              let path = fields["path"], let fileName = fields["fileName"], let scopeToken = fields["scopeToken"]
        else { return Self.laneBadRequest("invalid_request") }
        guard LaneFileName.isValid(fileName) else { return Self.laneBadRequest("invalid_file_name") }
        guard transferOffers.offers(.exportScopes, scopeToken) else { return Self.laneBadRequest("invalid_request") }
        guard let chosen = LanePathBookmark.encoded(forPath: path) else { return Self.laneBadRequest("invalid_path") }
        let arguments = LaneBookmarkFileNameScopeArguments(bookmark: chosen.bookmark, fileName: fileName,
                                                           scopeToken: scopeToken)
        return await transferReadResponse(tool: "export_plan", key: .exportPlan, arguments: arguments) { data in
            TransferPlanPayload(action: "export-plan", state: data).map { ($0, $0.offeredTokens) }
        }
    }
}
