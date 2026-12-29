// HTTPReadAPI+LaneCallFailure.swift
//
// How a gated lane route (HTTPReadAPI+LaneRoutes.swift) answers when its
// manager-lane method call fails.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// A failed lane call as 502 `{"error": code}`, with `retryAfterSeconds`
    /// when the lane was throttled or busy. A refusal's code comes from whatever
    /// answered on the lane port, so it passes through `ManagerLaneKnownCodes`;
    /// moot-mgr's own codes are reported as they are.
    static func laneCallFailureResponse(_ error: ManagerLaneCallError) -> HTTPResponse {
        let code = switch error {
        case .lane(.refused): ManagerLaneKnownCodes.filter(error.code)
        default: error.code
        }
        var body: [String: Any] = ["error": code]
        if let seconds = error.retryAfterSeconds { body["retryAfterSeconds"] = seconds }
        let data = (try? JSONSerialization.data(withJSONObject: body, options: [.sortedKeys]))
            ?? Data(#"{"error":"internal"}"#.utf8)
        return .json(status: 502, body: data)
    }
}
