// HTTPReadAPI+LaneControl.swift
//
// The `lane/*` control verbs: `HTTPReadAPI.applyLaneControl(path:body:client:keepAlive:)`
// runs each on the manager-lane client (S-527; MOOT_MGR_SPEC §14) as a check and
// hands that check to the keep-alive (S-555).

import Foundation

extension HTTPReadAPI {
    /// Run one manager-lane verb on `client`. A malformed body is refused as
    /// `invalid_request`; the reply never carries any part of the body, only the
    /// check's outcome. Each verb's check is recorded on `keepAlive`, which
    /// re-arms the automatic check from it by the policy that judges the automatic
    /// check, so a `finish` that failed before the server signature checked stops
    /// it; a refused body or an unknown verb records nothing. Each verb is a user
    /// verb, so it clears the client's stop latch when it started after the
    /// latched failure. Both
    /// gated surfaces (HTTP and the UDS channel) reach this through `applyControl`.
    static func applyLaneControl(
        path: String, body: Data, client: ManagerLaneClient, keepAlive: ManagerLaneKeepAlive? = nil
    ) async -> ControlResponse {
        let check: ManagerLaneCheck
        switch path {
        case "/api/control/lane/setup":
            guard let request = try? JSONDecoder().decode(LaneSetupRequest.self, from: body) else { return .of(LaneControlResult.invalidRequest) }
            check = await client.setUpCheck(code: request.code, password: request.password)
        case "/api/control/lane/connect":
            guard let request = try? JSONDecoder().decode(LaneConnectRequest.self, from: body) else { return .of(LaneControlResult.invalidRequest) }
            check = await client.connectCheck(password: request.password)
        case "/api/control/lane/status":
            check = await client.statusCheck()
        default:
            return .of(ControlResult(ok: false, detail: "unknown control verb"))
        }
        await keepAlive?.record(userCheck: check)
        return .of(LaneControlResult(check.outcome))
    }
}

// MARK: - Manager-lane verb payloads

private struct LaneSetupRequest: Decodable {
    let code: String
    let password: String
}

private struct LaneConnectRequest: Decodable {
    let password: String
}
