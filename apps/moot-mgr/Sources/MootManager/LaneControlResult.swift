// LaneControlResult.swift
//
// The reply of a `/api/control/lane/*` verb (MOOT_MGR_SPEC §14).

import Foundation

/// The reply of a `/api/control/lane/*` verb. `state` is `connected`,
/// `needs_password` or `refused`; `ok` is true for the first two. `error` is the
/// `ManagerLaneError` code, and `retryAfterSeconds` the daemon's Retry-After when
/// it throttled or was busy.
struct LaneControlResult: Encodable {
    let ok: Bool
    let state: String
    let error: String?
    let retryAfterSeconds: Int?

    static let invalidRequest = LaneControlResult(ok: false, state: "refused", error: "invalid_request", retryAfterSeconds: nil)

    init(ok: Bool, state: String, error: String?, retryAfterSeconds: Int?) {
        self.ok = ok
        self.state = state
        self.error = error
        self.retryAfterSeconds = retryAfterSeconds
    }

    init(_ outcome: ManagerLaneOutcome) {
        switch outcome {
        case .connected:
            self.init(ok: true, state: "connected", error: nil, retryAfterSeconds: nil)
        case .needsPassword:
            self.init(ok: true, state: "needs_password", error: nil, retryAfterSeconds: nil)
        case let .failed(error):
            self.init(ok: false, state: "refused", error: error.code, retryAfterSeconds: Self.retryAfter(error))
        }
    }

    private static func retryAfter(_ error: ManagerLaneError) -> Int? {
        switch error {
        case let .throttled(seconds), let .busy(seconds): seconds
        default: nil
        }
    }
}
