// HTTPReadAPI+EstateCancel.swift
//
// Feature 2, Estate setup (MOOT_MGR_SPEC §17): `POST /api/lane/estate/cancel`
// cancels a running operation through `moot_community_estate_cancel`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as `{"operationID"}` with a UUID (any other body is 400
    /// `invalid_request` with no lane call), then answer through
    /// `estateActionResponse` with the lowercased id sent and as the target.
    func estateCancelResponse(body: Data) async -> HTTPResponse {
        guard let raw = LaneSingleFieldBody.string(body, key: "operationID"), let uuid = UUID(uuidString: raw) else {
            return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8))
        }
        let id = uuid.uuidString.lowercased()
        return await estateActionResponse(action: "cancel", target: id,
                                          arguments: EstateCancelArguments(operationID: id))
    }
}
