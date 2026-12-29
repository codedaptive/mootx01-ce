// HTTPReadAPI+TransferRoutes.swift
//
// The transfer routes under `/api/lane/transfer` (MOOT_MGR_SPEC §17, feature
// 9), dispatched from `laneRoute(_:)` after its token check. A known transfer
// path asked with the wrong method, and any unknown path, falls back to
// `laneRoute(_:)`, which answers 405 or 404 from `laneRoutePaths`.
//
// The plan, scope and job ids a route takes must be ones the latest read or
// write offered (`transferOffers`, TransferOffers.swift). Nothing a transfer route
// answers carries record text (§17.2), and no typed path is echoed (§17.5).

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Answer one of the nine transfer routes; nil for any other method and
    /// path.
    func transferRoute(_ request: HTTPRequest) async -> HTTPResponse? {
        switch (request.method, request.path) {
        case ("POST", "/api/lane/transfer/import-source"):
            await transferImportSourceResponse(body: request.body)
        case ("POST", "/api/lane/transfer/import-plan"):
            await transferImportPlanResponse(body: request.body)
        case ("POST", "/api/lane/transfer/import-execute"):
            await transferExecuteResponse(direction: "import", key: .importPlan, body: request.body)
        case ("POST", "/api/lane/transfer/export-destination"):
            await transferExportDestinationResponse(body: request.body)
        case ("GET", "/api/lane/transfer/export-scopes"):
            await transferExportScopesResponse()
        case ("POST", "/api/lane/transfer/export-plan"):
            await transferExportPlanResponse(body: request.body)
        case ("POST", "/api/lane/transfer/export-execute"):
            await transferExecuteResponse(direction: "export", key: .exportPlan, body: request.body)
        case ("GET", "/api/lane/transfer/job"):
            await transferJobStatusResponse(query: request.query)
        case ("POST", "/api/lane/transfer/job-cancel"):
            await transferJobCancelResponse(body: request.body)
        default:
            nil
        }
    }
}
