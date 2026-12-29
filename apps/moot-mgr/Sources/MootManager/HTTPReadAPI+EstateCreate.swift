// HTTPReadAPI+EstateCreate.swift
//
// Feature 2, Estate setup (MOOT_MGR_SPEC §17): `POST /api/lane/estate/create`
// creates an estate through `moot_community_estate_create`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as `{"name"}`: a name of at most 256 UTF-8 bytes that is not
    /// all whitespace (any other body is 400 `invalid_request` with no lane call),
    /// then answer through `estateActionResponse` with the name as the target.
    func estateCreateResponse(body: Data) async -> HTTPResponse {
        guard let name = LaneSingleFieldBody.string(body, key: "name"), name.utf8.count <= 256,
              !name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        else { return .json(status: 400, body: Data(#"{"error":"invalid_request"}"#.utf8)) }
        return await estateActionResponse(action: "create", target: name, arguments: EstateCreateArguments(name: name))
    }
}
