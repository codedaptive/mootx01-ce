// HTTPReadAPI+TransferImportPlan.swift
//
// Transfer (MOOT_MGR_SPEC §17, feature 9): `POST /api/lane/transfer/import-plan`
// plans an import from a typed path through
// `moot_community_transfer_import_plan`. It is a read: a plan that may run
// becomes the import plan offer `import-execute` takes.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{"path"}` (otherwise 400 `invalid_request`), and
    /// turn the path into a bookmark (otherwise 400 `invalid_path`), both with
    /// no lane call; then answer through `transferReadResponse`: one call with
    /// the bookmark, `TransferPlanPayload`, and the plan's token as the import
    /// plan offer when it was planned and is permitted to run.
    func transferImportPlanResponse(body: Data) async -> HTTPResponse {
        guard let path = LaneStringFieldsBody.strings(body, keys: ["path"])?["path"]
        else { return Self.laneBadRequest("invalid_request") }
        guard let chosen = LanePathBookmark.encoded(forPath: path) else { return Self.laneBadRequest("invalid_path") }
        return await transferReadResponse(tool: "import_plan", key: .importPlan,
                                          arguments: LaneBookmarkArguments(bookmark: chosen.bookmark)) { data in
            TransferPlanPayload(action: "import-plan", state: data).map { ($0, $0.offeredTokens) }
        }
    }
}
