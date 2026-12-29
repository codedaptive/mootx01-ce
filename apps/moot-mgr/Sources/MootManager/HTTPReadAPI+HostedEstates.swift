// HTTPReadAPI+HostedEstates.swift
//
// Feature 3, Hosted estates (MOOT_MGR_SPEC §17): `GET /api/lane/hosted-estates`
// lists the estates the daemon serves, through the manager lane.

import AriaMCPWire
import Foundation
import LoopbackHTTP
import ServingLib

extension HTTPReadAPI {
    /// Call the hosted-estates method with no params (the daemon refuses any)
    /// and answer 200 with `HostedEstatesPayload`; a result that does not read as
    /// a listing is 502 `bad_response`, and a failed call is the lane's 502.
    func hostedEstatesResponse() async -> HTTPResponse {
        switch await laneClient.call(method: ServingProfile.mootx01.hostedEstatesMethod) {
        case let .success(result):
            guard let payload = HostedEstatesPayload(result: result),
                  let body = try? APIJSON.encode(payload)
            else { return .json(status: 502, body: Data(#"{"error":"bad_response"}"#.utf8)) }
            return .json(status: 200, body: body)
        case let .failure(error):
            return Self.laneCallFailureResponse(error)
        }
    }
}
