// HTTPReadAPI+TransferExportScopes.swift
//
// Transfer (MOOT_MGR_SPEC §17, feature 9): `GET /api/lane/transfer/export-scopes`
// reads the scopes an export may cover through
// `moot_community_transfer_export_scopes`. It is a read: every scope token it
// returns becomes the export scopes offer `export-plan` takes.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer through `transferReadResponse`: one call with no arguments,
    /// `ExportScopesPayload`, and every scope token as the export scopes offer.
    func transferExportScopesResponse() async -> HTTPResponse {
        await transferReadResponse(tool: "export_scopes", key: .exportScopes, arguments: EmptyLaneArguments()) { data in
            ExportScopesPayload(state: data).map { ($0, Set($0.scopes.map(\.scopeToken))) }
        }
    }
}
