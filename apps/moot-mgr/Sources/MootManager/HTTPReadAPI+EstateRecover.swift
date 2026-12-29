// HTTPReadAPI+EstateRecover.swift
//
// Feature 2, Estate setup (MOOT_MGR_SPEC §17): `POST /api/lane/estate/recover`
// runs one recovery choice through `moot_community_estate_recover`. A choice
// may destroy data, so the route accepts only a choice the daemon offered in
// the latest lifecycle state an estate route read; it holds no default.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as `{"choiceID"}` with a choice id `estateOffers` offers (any
    /// other body, or a choice not offered, is 400 `invalid_request` with no lane
    /// call), then answer through `estateActionResponse` with the choice id as
    /// the target.
    func estateRecoverResponse(body: Data) async -> HTTPResponse {
        guard let choice = LaneSingleFieldBody.string(body, key: "choiceID"), estateOffers.offersChoice(choice)
        else { return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8)) }
        return await estateActionResponse(action: "recover", target: choice,
                                          arguments: EstateRecoverArguments(choiceID: choice))
    }
}
