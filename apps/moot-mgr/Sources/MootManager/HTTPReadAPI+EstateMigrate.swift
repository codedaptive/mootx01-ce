// HTTPReadAPI+EstateMigrate.swift
//
// Feature 2, Estate setup (MOOT_MGR_SPEC §17): `POST /api/lane/estate/migrate`
// starts a plan id the latest estate read offered (`estateOffers`) through
// `moot_community_estate_migrate`. The page follows its progress through
// `GET /api/lane/estate`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as `{"planID"}` with a UUID equal to the plan id
    /// `estateOffers` offers (any other body, or a plan not offered, is 400
    /// `invalid_request` with no lane call), then answer through
    /// `estateActionResponse` with the lowercased id sent and as the target.
    func estateMigrateResponse(body: Data) async -> HTTPResponse {
        guard let raw = LaneSingleFieldBody.string(body, key: "planID"), let uuid = UUID(uuidString: raw),
              estateOffers.offersPlan(uuid) else {
            return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8))
        }
        let id = uuid.uuidString.lowercased()
        return await estateActionResponse(action: "migrate", target: id, arguments: EstateMigrateArguments(planID: id))
    }
}
